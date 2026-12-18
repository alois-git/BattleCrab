/*
 * Copyright (c) 2013 L2jMobius
 * 
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 * 
 * The above copyright notice and this permission notice shall be
 * included in all copies or substantial portions of the Software.
 * 
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
 * WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
 * IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
 */
package handlers.bypass.communityboard;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Logger;

import org.l2jmobius.gameserver.communitybbs.BB.Forum;
import org.l2jmobius.gameserver.communitybbs.Manager.TopicBBSManager;
import org.l2jmobius.gameserver.data.sql.ClanTable;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.clan.Clan;
import org.l2jmobius.gameserver.entity.clan.ClanMember;
import org.l2jmobius.gameserver.handler.CommunityBoardHandler;
import org.l2jmobius.gameserver.handler.IWriteBoardHandler;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.util.HtmlUtil;

/**
 * Handles the logic for the clan community board.<br>
 * This class allows players to interact with and write messages on a specific board associated with a {@code Clan}.
 * @author Zoey76, Skache
 */
public class ClanBoard implements IWriteBoardHandler
{
	private static final Logger LOGGER = Logger.getLogger(ClanBoard.class.getName());
	private static final String[] COMMANDS =
	{
		"_bbsclan",
		"_bbsclan_list",
		"_bbsclan_clanhome"
	};
	
	/**
	 * Retrieves the list of supported commands.<br>
	 * This method returns all valid command strings for this board.
	 * @return an array of {@code String} containing the allowed commands.
	 */
	@Override
	public String[] getCommandList()
	{
		return COMMANDS;
	}
	
	/**
	 * Processes bypass commands related to the clan board.<br>
	 * It handles listing clans, viewing clan homes, and managing notices.
	 * @param command The string command sent by the player.
	 * @param player The {@code Player} object who executed the command.
	 * @return {@code true} if the command was processed successfully.
	 */
	@Override
	public boolean onCommand(String command, Player player)
	{
		if (command.equals("_bbsclan"))
		{
			CommunityBoardHandler.getInstance().addBypass(player, "Clan", command);
			final Clan clan = player.getClan();
			if ((clan == null) || (clan.getLevel() < 2))
			{
				clanList(player, 1);
			}
			else
			{
				clanHome(player);
			}
		}
		else if (command.startsWith("_bbsclan_clanlist"))
		{
			CommunityBoardHandler.getInstance().addBypass(player, "Clan List", command);
			if (command.equals("_bbsclan_clanlist"))
			{
				clanList(player, 1);
			}
			else if (command.startsWith("_bbsclan_clanlist;"))
			{
				try
				{
					clanList(player, Integer.parseInt(command.split(";")[1]));
				}
				catch (Exception e)
				{
					clanList(player, 1);
					LOGGER.warning(ClanBoard.class.getSimpleName() + ": " + player + " send invalid clan list bypass " + command + "!");
				}
			}
		}
		else if (command.startsWith("_bbsclan_clanhome"))
		{
			CommunityBoardHandler.getInstance().addBypass(player, "Clan Home", command);
			if (command.equals("_bbsclan_clanhome"))
			{
				clanHome(player);
			}
			else if (command.startsWith("_bbsclan_clanhome;"))
			{
				try
				{
					final String[] params = command.split(";");
					final int clanId = Integer.parseInt(params[1]);
					// Only members reach the boards of their own clan.
					if ((params.length > 2) && (player.getClanId() == clanId) && (params[2].equals("announce") || params[2].equals("cbb")))
					{
						showClanBoard(player, params[2]);
					}
					else
					{
						clanHome(player, clanId);
					}
				}
				catch (Exception e)
				{
					clanHome(player);
					LOGGER.warning(ClanBoard.class.getSimpleName() + ": " + player + " send invalid clan home bypass " + command + "!");
				}
			}
		}
		else if (command.startsWith("_bbsclan_clannotice_edit;"))
		{
			CommunityBoardHandler.getInstance().addBypass(player, "Clan Edit", command);
			clanNotice(player, player.getClanId());
		}
		else if (command.startsWith("_bbsclan_clannotice_enable"))
		{
			CommunityBoardHandler.getInstance().addBypass(player, "Clan Notice Enable", command);
			final Clan clan = player.getClan();
			if (clan != null)
			{
				clan.setNoticeEnabled(true);
			}
			
			clanNotice(player, player.getClanId());
		}
		else if (command.startsWith("_bbsclan_clannotice_disable"))
		{
			CommunityBoardHandler.getInstance().addBypass(player, "Clan Notice Disable", command);
			final Clan clan = player.getClan();
			if (clan != null)
			{
				clan.setNoticeEnabled(false);
			}
			
			clanNotice(player, player.getClanId());
		}
		else if (command.startsWith("_bbsclan;mail"))
		{
			CommunityBoardHandler.getInstance().addBypass(player, "Clan Mail", command);
			final Clan clan = player.getClan();
			if (clan != null)
			{
				sendClanMail(player, clan.getId());
			}
		}
		else
		{
			CommunityBoardHandler.separateAndSend("<html><body><br><br><center>Command " + command + " needs development.</center><br><br></body></html>", player);
		}
		
		return true;
	}
	
	/**
	 * Displays the clan notice interface to a specific player.<br>
	 * It checks if the clan level is sufficient to have communities.<br>
	 * If the player is the leader, it allows them to edit the notice.<br>
	 * Otherwise, it displays the current notice for viewing.
	 * @param player The {@code Player} who is viewing the notice.
	 * @param clanId The unique identifier of the clan.
	 */
	private void clanNotice(Player player, int clanId)
	{
		final Clan cl = ClanTable.getInstance().getClan(clanId);
		if (cl != null)
		{
			if (cl.getLevel() < 2)
			{
				player.sendPacket(SystemMessageId.THERE_ARE_NO_COMMUNITIES_IN_MY_CLAN_CLAN_COMMUNITIES_ARE_ALLOWED_FOR_CLANS_WITH_SKILL_LEVELS_OF_2_AND_HIGHER);
				onCommand("_bbsclan_clanlist", player);
			}
			else
			{
				StringBuilder html = new StringBuilder();
				html.append("<html><body><br><table><tr><td FIXWIDTH=15>&nbsp;</td><td width=630 height=30 align=left><a action=\"bypass _bbshome\">Home</a>&nbsp;&gt;<a action=\"bypass _bbsclan_clanlist\">&nbsp;&amp;$809;</a>&nbsp;&gt;<a action=\"bypass _bbsclan_clanhome;");
				html.append(clanId);
				html.append("\">&amp;$802;</a></td></tr></table>");
				html.append("<table border=0 cellspacing=0 cellpadding=0 width=625 bgcolor=000000>");
				html.append("<tr><td height=10></td></tr>");
				html.append("<tr><td fixWIDTH=5></td><td fixWIDTH=630>");
				html.append("<a action=\"bypass _bbsclan_clanhome;");
				html.append(clanId);
				html.append(";announce\">[Clan Announcement]</a>&nbsp;&nbsp;");
				html.append("<a action=\"bypass _bbsclan_clanhome;");
				html.append(clanId);
				html.append(";cbb\">[Clan Bulletin Board]</a>&nbsp;&nbsp;");
				html.append("<a action=\"bypass _bbsclan_clanhome;");
				html.append(clanId);
				html.append(";cbb\">[Clan Management]</a>&nbsp;&nbsp;");
				html.append("<a action=\"bypass _bbsclan;mail\">[Clan Mail]</a>&nbsp;&nbsp;");
				html.append("[Clan Notice]</a>&nbsp;&nbsp;");
				html.append("</td><td fixWIDTH=5></td></tr>");
				html.append("<tr><td height=10></td></tr>");
				html.append("</table>");
				if (player.isClanLeader())
				{
					html.append("<br><br><center><table width=610 border=0 cellspacing=0 cellpadding=0><tr><td fixwidth=610><font color=\"AAAAAA\">The Clan Notice function allows the clan leader to send messages through a pop-up window to clan members at login.</font> </td></tr><tr><td height=20></td></tr>");
					final Clan clan = player.getClan();
					if (clan.isNoticeEnabled())
					{
						html.append("<tr><td fixwidth=610> Clan Notice Function:&nbsp;&nbsp;&$227;&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;&nbsp;<a action=\"bypass _bbsclan_clannotice_disable\">&$228;</a>");
					}
					else
					{
						html.append("<tr><td fixwidth=610> Clan Notice Function:&nbsp;&nbsp;<a action=\"bypass _bbsclan_clannotice_enable\">&$227;</a>&nbsp;&nbsp;&nbsp;/&nbsp;&nbsp;&nbsp;$228;");
					}
					
					html.append("</td></tr></table><img src=\"L2UI.Squaregray\" width=\"610\" height=\"1\"><br> <br><table width=610 border=0 cellspacing=2 cellpadding=0><tr><td>Edit Notice: </td></tr><tr><td height=5></td></tr><tr><td><MultiEdit var =\"Content\" width=610 height=100></td></tr></table><br><table width=610 border=0 cellspacing=0 cellpadding=0><tr><td height=5></td></tr><tr><td align=center FIXWIDTH=65><button value=\"&$140;\" action=\"Write Notice Set _ Content Content Content\" back=\"L2UI_CH3.Button.bigbutton2_down\" width=65 height=20 fore=\"L2UI_CH3.Button.bigbutton2\" ></td><td align=center FIXWIDTH=45></td><td align=center FIXWIDTH=500></td></tr></table></center></body></html>");
					HtmlUtil.sendCBHtml(player, html.toString(), clan.getNotice());
				}
				else
				{
					html.append("<img src=\"L2UI.squareblank\" width=\"1\" height=\"10\"><center><table border=0 cellspacing=0 cellpadding=0><tr><td>You are not your clan's leader, and therefore cannot change the clan notice</td></tr></table>");
					final Clan clan = player.getClan();
					if (clan.isNoticeEnabled())
					{
						html.append("<table border=0 cellspacing=0 cellpadding=0><tr><td>The current clan notice:</td></tr><tr><td fixwidth=5></td><td FIXWIDTH=630 align=left>" + clan.getNotice() + "</td><td fixqqwidth=5></td></tr></table>");
					}
					html.append("</center></body></html>");
					CommunityBoardHandler.separateAndSend(html.toString(), player);
				}
			}
		}
	}
	
	/**
	 * Displays a paginated list of clans to the player.<br>
	 * This method generates an HTML table containing clan details based on the provided page index.<br>
	 * It handles navigation buttons and sends the final message via {@code CommunityBoardHandler}.
	 * @param player The {@code Player} who will receive the clan list.
	 * @param indexValue The page number to display.
	 */
	private void clanList(Player player, int indexValue)
	{
		int index = indexValue;
		if (index < 1)
		{
			index = 1;
		}
		
		final StringBuilder html = new StringBuilder(2048);
		html.append("<html><body><br><center><table><tr><td FIXWIDTH=15>&nbsp;</td><td width=630 height=30 align=left><a action=\"bypass _bbshome\">Home</a>&nbsp;>&nbsp;&amp;$809;</td></tr></table>");
		html.append("<table border=0 cellspacing=0 cellpadding=0 width=625>");
		html.append("<tr><td height=10></td></tr>");
		html.append("<tr><td fixWIDTH=5></td><td fixWIDTH=630>");
		
		// Show "GO TO MY CLAN" button if player has a clan.
		if (player.getClan() != null)
		{
			html.append("<a action=\"bypass _bbsclan_clanhome;").append(player.getClan().getId());
			html.append("\">[GO TO MY CLAN]</a>&nbsp;&nbsp;");
		}
		else
		{
			html.append("<img src=\"L2UI.SquareBlank\" width=\"0\" height=\"0\">&nbsp;&nbsp;");
		}
		
		html.append("</td><td fixWIDTH=5></td></tr>");
		html.append("<tr><td height=10></td></tr>");
		html.append("</table><br>");
		html.append("<table border=0 cellspacing=0 cellpadding=2 bgcolor=000000 width=625>");
		html.append("<tr><td FIXWIDTH=5></td><td FIXWIDTH=200 align=center>CLAN NAME</td><td FIXWIDTH=200 align=center>CLAN LEADER</td>");
		html.append("<td FIXWIDTH=100 align=center>CLAN LEVEL</td><td FIXWIDTH=100 align=center>CLAN MEMBERS</td><td FIXWIDTH=5></td></tr>");
		html.append("</table><img src=\"L2UI.Squareblank\" width=\"1\" height=\"5\">");
		
		int startIndex = (index - 1) * 10;
		int endIndex = startIndex + 10;
		
		int i = 0;
		int currentIndex = 0;
		for (Clan cl : ClanTable.getInstance().getClans())
		{
			if ((currentIndex >= startIndex) && (currentIndex < endIndex))
			{
				html.append("<img src=\"L2UI.SquareBlank\" width=\"610\" height=\"3\"><table border=0 cellspacing=0 cellpadding=0 width=610><tr> <td FIXWIDTH=5></td><td FIXWIDTH=200 align=center><a action=\"bypass _bbsclan_clanhome;");
				html.append(cl.getId());
				html.append("\">");
				html.append(cl.getName());
				html.append("</a></td><td FIXWIDTH=200 align=center>");
				html.append(cl.getLeaderName());
				html.append("</td><td FIXWIDTH=100 align=center>");
				html.append(cl.getLevel());
				html.append("</td><td FIXWIDTH=100 align=center>");
				html.append(cl.getMembersCount());
				html.append("</td><td FIXWIDTH=5></td></tr><tr><td height=5></td></tr></table><img src=\"L2UI.SquareBlank\" width=\"610\" height=\"3\"><img src=\"L2UI.SquareGray\" width=\"610\" height=\"1\">");
			}
			
			currentIndex++;
			if (currentIndex >= endIndex)
			{
				break;
			}
		}
		
		html.append("<img src=\"L2UI.SquareBlank\" width=\"610\" height=\"2\"><table cellpadding=0 cellspacing=2 border=0><tr>");
		if (index == 1)
		{
			html.append("<td><button action=\"\" back=\"l2ui_ch3.prev1_down\" fore=\"l2ui_ch3.prev1\" width=16 height=16 ></td>");
		}
		else
		{
			html.append("<td><button action=\"bypass _bbsclan_clanlist;");
			html.append(index - 1);
			html.append("\" back=\"l2ui_ch3.prev1_down\" fore=\"l2ui_ch3.prev1\" width=16 height=16 ></td>");
		}
		
		int nbp = Math.ceilDiv(ClanTable.getInstance().getClanCount(), 10); // Calculate number of pages
		for (i = 1; i <= nbp; i++)
		{
			if (i == index)
			{
				html.append("<td> ");
				html.append(i);
				html.append(" </td>");
			}
			else
			{
				html.append("<td><a action=\"bypass _bbsclan_clanlist;");
				html.append(i);
				html.append("\"> ");
				html.append(i);
				html.append(" </a></td>");
			}
		}
		
		if (index == nbp)
		{
			html.append("<td><button action=\"\" back=\"l2ui_ch3.next1_down\" fore=\"l2ui_ch3.next1\" width=16 height=16 ></td>");
		}
		else
		{
			html.append("<td><button action=\"bypass _bbsclan_clanlist;");
			html.append(index + 1);
			html.append("\" back=\"l2ui_ch3.next1_down\" fore=\"l2ui_ch3.next1\" width=16 height=16 ></td>");
		}
		html.append("</tr></table><table border=0 cellspacing=0 cellpadding=0><tr><td width=610><img src=\"sek.cbui141\" width=\"610\" height=\"1\"></td></tr></table><table border=0><tr><td><combobox width=75 var=keyword list=\"Clan Name;Clan Ruler\"></td><td><edit var = \"Search\" width=130 height=11 length=\"16\"></td>" + "<td><button value=\"&$420;\" action=\"Write Search -1 0 Search keyword keyword\" back=\"L2UI_CH3.Button.bigbutton2_down\" width=65 height=20 fore=\"L2UI_CH3.Button.bigbutton2\"> </td> </tr></table><br><br></center></body></html>");
		CommunityBoardHandler.separateAndSend(html.toString(), player);
	}
	
	/**
	 * Teleports the {@code Player} to their clan home.<br>
	 * This method retrieves the current clan ID from the {@code Player}.<br>
	 * It then calls the overloaded {@code clanHome} method with that ID.
	 * @param player The {@code Player} who will be teleported.
	 */
	private void clanHome(Player player)
	{
		clanHome(player, player.getClan().getId());
	}
	
	/**
	 * Displays the home page for a specific clan.<br>
	 * It checks if the clan exists and meets the minimum level requirement.<br>
	 * If requirements are met, it sends an HTML layout with clan details to the player.
	 * @param player The {@code Player} who is viewing the board.
	 * @param clanId The unique identifier of the {@code Clan}.
	 */
	private void clanHome(Player player, int clanId)
	{
		final Clan cl = ClanTable.getInstance().getClan(clanId);
		if (cl != null)
		{
			final int clanLevel = cl.getLevel();
			if (clanLevel < 2)
			{
				player.sendPacket(SystemMessageId.THERE_ARE_NO_COMMUNITIES_IN_MY_CLAN_CLAN_COMMUNITIES_ARE_ALLOWED_FOR_CLANS_WITH_SKILL_LEVELS_OF_2_AND_HIGHER);
				onCommand("_bbsclan_clanlist", player);
			}
			else
			{
				StringBuilder html = new StringBuilder();
				html.append("<html><body><br><table><tr><td FIXWIDTH=15>&nbsp;</td><td width=630 height=30 align=left><a action=\"bypass _bbshome\">Home</a> &nbsp;&gt; <a action=\"bypass _bbsclan_clanlist\">&nbsp;&amp;$809;</a>&nbsp;&gt;");
				html.append("&amp;$802; </a></td></tr></table>");
				
				// Add the background table (without buttons) for everyone.
				html.append("<table border=0 cellspacing=0 cellpadding=0 width=625 bgcolor=000000>");
				html.append("<tr><td height=10></td></tr>");
				html.append("<tr><td fixWIDTH=5></td><td fixwidth=630>");
				
				// Clan members reach the clan boards, only the clan leader the management links.
				if (player.getClanId() == clanId)
				{
					html.append("<a action=\"bypass _bbsclan_clanhome;");
					html.append(clanId);
					html.append(";announce\">[Clan Announcement]</a>&nbsp;&nbsp;");
					html.append("<a action=\"bypass _bbsclan_clanhome;");
					html.append(clanId);
					html.append(";cbb\">[Clan Bulletin Board]</a>&nbsp;&nbsp;");
				}
				else
				{
					html.append("<img src=\"L2UI.SquareBlank\" width=\"0\" height=\"0\">&nbsp;&nbsp;");
				}
				
				if (player.getObjectId() == cl.getLeaderId())
				{
					html.append("<a action=\"bypass _bbsclan_clanhome;");
					html.append(clanId);
					html.append(";cbb\">[Clan Management]</a>&nbsp;&nbsp;");
					html.append("<a action=\"bypass _bbsclan;mail\">[Clan Mail]</a>&nbsp;&nbsp;");
					html.append("<a action=\"bypass _bbsclan_clannotice_edit;");
					html.append(clanId);
					html.append(";cnotice\">[Clan Notice]</a>&nbsp;&nbsp;");
				}
				
				html.append("</td><td fixWIDTH=5></td></tr>");
				html.append("<tr><td height=10></td></tr></table>");
				html.append("<table border=0 cellspacing=0 cellpadding=0 width=610><tr><td height=10></td></tr>");
				html.append("<tr><td fixWIDTH=5></td><td fixwidth=290 valign=top></td>");
				html.append("<td fixWIDTH=5></td><td fixWIDTH=5 align=center valign=top><img src=\"l2ui.squaregray\" width=2 height=128></td>");
				html.append("<td fixWIDTH=5></td><td fixwidth=295><table border=0 cellspacing=0 cellpadding=0 width=295>");
				html.append("<tr><td fixWIDTH=100 align=left>CLAN NAME</td><td fixWIDTH=195 align=left>");
				html.append(cl.getName());
				html.append("</td></tr>");
				html.append("<tr><td height=7></td></tr>");
				html.append("<tr><td fixWIDTH=100 align=left>CLAN LEVEL</td><td fixWIDTH=195 align=left height=16>");
				html.append(clanLevel);
				html.append("</td></tr>");
				html.append("<tr><td height=7></td></tr>");
				html.append("<tr><td fixWIDTH=100 align=left>CLAN MEMBERS</td><td fixWIDTH=195 align=left height=16>");
				html.append(cl.getMembersCount());
				html.append("</td></tr>");
				html.append("<tr><td height=7></td></tr>");
				html.append("<tr><td fixWIDTH=100 align=left>CLAN LEADER</td><td fixWIDTH=195 align=left height=16>");
				html.append(cl.getLeaderName());
				html.append("</td></tr>");
				html.append("<tr><td height=7></td></tr>");
				html.append("<tr><td fixWIDTH=100 align=left>ALLIANCE</td><td fixWIDTH=195 align=left height=16>");
				final String allyName = cl.getAllyName();
				html.append((allyName != null) ? allyName : "");
				html.append("</td></tr></table></td><td fixWIDTH=5></td></tr>");
				html.append("<tr><td height=10></td></tr></table>");
				html.append("<img src=\"L2UI.squareblank\" width=\"1\" height=\"5\"><img src=\"L2UI.squaregray\" width=\"610\" height=\"1\"><br></center><br> <br></body></html>");
				CommunityBoardHandler.separateAndSend(html.toString(), player);
			}
		}
	}
	
	/**
	 * Shows the announcement or free board of the {@code Player} clan.
	 * @param player The {@code Player} who opened the board.
	 * @param type {@code announce} for the announcement board, {@code cbb} for the free board.
	 */
	private void showClanBoard(Player player, String type)
	{
		final Clan clan = player.getClan();
		final Forum forum = (clan == null) ? null : clan.getBoard(type.equals("announce") ? Clan.ANNOUNCEMENT_BOARD : Clan.FREE_BOARD);
		if (forum == null)
		{
			clanHome(player);
			return;
		}
		
		TopicBBSManager.getInstance().parsecmd("_bbstopics;read;" + forum.getID(), player);
	}
	
	/**
	 * This method handles the logic for searching clans.<br>
	 * It filters clans based on the provided criteria.<br>
	 * It then generates and sends an HTML response to the {@code Player}.
	 * @param player The {@code Player} who is performing the search.
	 * @param searchType The type of search to perform.
	 * @param searchKeyword The keyword used to filter the results.
	 */
	private void clanSearch(Player player, String searchType, String searchKeyword)
	{
		List<Clan> clans = filterClans(searchType, searchKeyword);
		StringBuilder html = generateSearchHtml(player, clans, searchType, searchKeyword);
		CommunityBoardHandler.separateAndSend(html.toString(), player);
	}
	
	/**
	 * Filters the list of available clans based on specific criteria.<br>
	 * It checks for matches in clan names or leader names.
	 * @param searchType The category used to filter the results.
	 * @param searchKeyword The text string to look for within the chosen category.
	 * @return A {@code List} of {@code Clan} objects that match the search criteria.
	 */
	private List<Clan> filterClans(String searchType, String searchKeyword)
	{
		List<Clan> clans = new ArrayList<>();
		
		if (!searchType.isEmpty() && !searchKeyword.isEmpty())
		{
			boolean searchByName = searchType.equalsIgnoreCase("Clan Name");
			boolean searchByLeader = searchType.equalsIgnoreCase("Clan Ruler");
			
			for (Clan clan : ClanTable.getInstance().getClans())
			{
				boolean matches = false;
				
				if (searchByName && clan.getName().toLowerCase().contains(searchKeyword.toLowerCase()))
				{
					matches = true;
				}
				
				if (searchByLeader)
				{
					ClanMember leader = clan.getLeader();
					if ((leader != null) && leader.getName().toLowerCase().contains(searchKeyword.toLowerCase()))
					{
						matches = true;
					}
				}
				
				if (matches)
				{
					clans.add(clan);
				}
			}
		}
		
		return clans;
	}
	
	/**
	 * Generates the HTML content for the clan search results page.<br>
	 * It builds a table displaying information about clans based on the provided list.<br>
	 * If no clans are found, it displays a message indicating that no matches were found.
	 * @param player The {@code Player} who is performing the search.
	 * @param clans A {@code List} of {@code Clan} objects to be displayed in the results.
	 * @param searchType The type of search being performed, such as "Clan Name" or "Clan Ruler".
	 * @param searchKeyword The specific text used to filter the clans.
	 * @return A {@code StringBuilder} containing the complete HTML string.
	 */
	private StringBuilder generateSearchHtml(Player player, List<Clan> clans, String searchType, String searchKeyword)
	{
		StringBuilder html = new StringBuilder(2048);
		html.append("<html><body><br><br><center><br1><br1><table border=0 cellspacing=0 cellpadding=0><tr><td FIXWIDTH=15>&nbsp;</td><td width=610 height=30 align=left>");
		html.append("<a action=\"bypass _bbshome\">Home</a> &nbsp;&gt; <a action=\"bypass _bbsclan_clanlist\">&nbsp;&amp;$809;</a>");
		if (!searchKeyword.isEmpty())
		{
			html.append("&nbsp;&gt; <a action=\"bypass _bbsclan_clanlist\"> Search </a>");
		}
		html.append("</td></tr></table><table border=0 cellspacing=0 cellpadding=0 width=625 bgcolor=000000><tr><td height=10></td></tr><tr><td fixWIDTH=5></td><td fixWIDTH=630><a action=\"bypass _bbsclan_clanhome;");
		final Clan myClan = player.getClan();
		html.append(myClan != null ? myClan.getId() : 0);
		html.append("\">[GO TO MY CLAN]</a>&nbsp;&nbsp;</td><td fixWIDTH=5></td></tr><tr><td height=10></td></tr></table><br><table border=0 cellspacing=0 cellpadding=2 bgcolor=000000 width=625><tr><td FIXWIDTH=5></td><td FIXWIDTH=200 align=center>CLAN NAME</td><td FIXWIDTH=200 align=center>CLAN LEADER</td><td FIXWIDTH=100 align=center>CLAN LEVEL</td><td FIXWIDTH=100 align=center>CLAN MEMBERS</td><td FIXWIDTH=5></td></tr></table><img src=\"L2UI.Squareblank\" width=\"1\" height=\"5\">");
		
		if (!clans.isEmpty())
		{
			for (Clan clan : clans)
			{
				html.append("<img src=\"L2UI.SquareBlank\" width=\"610\" height=\"3\"><table border=0 cellspacing=0 cellpadding=0 width=610><tr><td FIXWIDTH=5></td><td FIXWIDTH=200 align=center><a action=\"bypass _bbsclan_clanhome;");
				html.append(clan.getId());
				html.append("\">");
				html.append(clan.getName());
				html.append("</a></td><td FIXWIDTH=200 align=center>");
				html.append(clan.getLeaderName());
				html.append("</td><td FIXWIDTH=100 align=center>");
				html.append(clan.getLevel());
				html.append("</td><td FIXWIDTH=100 align=center>");
				html.append(clan.getMembersCount());
				html.append("</td><td FIXWIDTH=5></td></tr><tr><td height=5></td></tr></table><img src=\"L2UI.SquareBlank\" width=\"610\" height=\"3\"><img src=\"L2UI.SquareGray\" width=\"610\" height=\"1\">");
			}
		}
		else
		{
			html.append("<br><br><font>No ");
			html.append(searchType.equalsIgnoreCase("Clan Name") ? "clans" : "rulers");
			html.append(" found matching the name: </font>");
			html.append(searchKeyword);
			html.append("<br><br>");
		}
		
		html.append("<img src=\"L2UI.SquareBlank\" width=\"610\" height=\"2\"><table cellpadding=0 cellspacing=2 border=0><tr><td><combobox width=75 var=keyword list=\"Clan Name;Clan Ruler\"></td><td><edit var = \"Search\" width=130 height=11 length=\"16\"></td><td><button value=\"Search\" action=\"Write Search -1 0 Search keyword keyword\" back=\"L2UI_CH3.Button.bigbutton2_down\" width=65 height=20 fore=\"L2UI_CH3.Button.bigbutton2\"> </td></tr></table><br><br></center></body></html>");
		
		return html;
	}
	
	/**
	 * Generates the HTML content for a clan mail message.<br>
	 * This method builds a formatted table with input fields for the title and content.<br>
	 * It includes navigation links and buttons to send or list clans.
	 * @param player The {@code Player} who is viewing the mail interface.
	 * @param clanId The unique identifier of the target clan.
	 * @param clanName The display name of the target clan.
	 * @return A {@code String} containing the full HTML body for the mail window.
	 */
	public String generateClanMailHtml(Player player, int clanId, String clanName)
	{
		StringBuilder html = new StringBuilder();
		html.append("<html><body><br>");
		html.append("<table width=610>");
		html.append("<tr>");
		html.append("<td width=15>&nbsp;</td>");
		html.append("<td width=595 height=30>");
		html.append("<a action=\"bypass _bbshome\">Home</a>&nbsp;>&nbsp;");
		html.append("<a action=\"bypass _bbsclan_clanlist\">&nbsp;&amp;$809;</a>&nbsp;>&nbsp;");
		html.append("<a action=\"bypass _bbsclan_clanhome;");
		html.append(clanId);
		html.append("\">&$802;</a>");
		html.append("</td>");
		html.append("</tr>");
		html.append("</table>");
		html.append("<img src=\"L2UI.squaregray\" width=610 height=1><br>");
		html.append("<table width=610>");
		html.append("<tr>");
		html.append("<td align=right width=60 height=24>Recipient:</td>");
		html.append("<td width=540 height=24>");
		html.append(clanName);
		html.append(" Clan Members</td>");
		html.append("</tr><tr>");
		html.append("<td align=right height=24>&$413;:</td>");
		html.append("<td><edit var=\"Title\" width=540 height=13 length=128></td>");
		html.append("</tr><tr>");
		html.append("<td valign=top align=right height=24>&$427;:</td>");
		html.append("<td><MultiEdit var=\"Content\" width=540 height=313></td>");
		html.append("</tr>");
		html.append("</table><br>");
		html.append("<img src=\"L2UI.squaregray\" width=610 height=1><br>");
		html.append("<table width=610>");
		html.append("<tr>");
		html.append("<td width=465 align=center></td>");
		html.append("<td width=70 align=center>");
		html.append("<button value=\"&$1078;\" action=\"Write CMail mail " + clanId + " Title Title Content\" back=\"L2UI_CH3.Button.bigbutton2_down\" width=65 height=20 fore=\"L2UI_CH3.Button.bigbutton2\"></td>");
		html.append("<td width=70 align=center>");
		html.append("<button value=\"&$141;\" action=\"bypass _bbsclan_clanlist\" back=\"L2UI_CH3.Button.bigbutton2_down\" width=65 height=20 fore=\"L2UI_CH3.Button.bigbutton2\"></td>");
		html.append("<td width=5></td>");
		html.append("</tr>");
		html.append("</table>");
		html.append("</body></html>");
		return html.toString();
	}
	
	/**
	 * Sends a mail to the clan leader based on the provided {@code clanId}.<br>
	 * This method checks if the {@code Player} is the leader of the specified clan.<br>
	 * If the requirements are met, it generates and sends the mail content.
	 * @param player The {@code Player} who is initiating the action.
	 * @param clanId The unique identifier for the clan.
	 */
	private void sendClanMail(Player player, int clanId)
	{
		final Clan clan = ClanTable.getInstance().getClan(clanId);
		if (clan == null)
		{
			return;
		}
		
		if ((player.getClanId() != clanId) || !player.isClanLeader())
		{
			player.sendPacket(SystemMessageId.ONLY_THE_CLAN_LEADER_IS_ENABLED);
			clanList(player, 1);
			return;
		}
		
		// Clan mail is available from clan level 2.
		if (clan.getLevel() < 2)
		{
			player.sendMessage("Clan mail can only be sent by clans of level 2 or above.");
			clanList(player, 1);
			return;
		}
		
		String content = generateClanMailHtml(player, clanId, clan.getName());
		CommunityBoardHandler.separateAndSend(content, player);
	}
	
	/**
	 * Processes various community board commands for the player.<br>
	 * This method handles setting clan notices, sending clan mail, and searching clans.<br>
	 * It validates the input arguments to perform the requested action.
	 * @param player The {@code Player} executing the command.
	 * @param arg1 The first argument identifying the command type.
	 * @param arg2 The second argument used for IDs or specific flags.
	 * @param arg3 The third argument containing content or keywords.
	 * @param arg4 The fourth argument for additional data like search types.
	 * @param arg5 The fifth argument for additional data like mail subjects.
	 * @return {@code true} if the command was successfully processed, otherwise {@code false}.
	 */
	@Override
	public boolean writeCommunityBoardCommand(Player player, String arg1, String arg2, String arg3, String arg4, String arg5)
	{
		final Clan clan = ClanTable.getInstance().getClan(player.getClanId());
		
		if ("Set".equalsIgnoreCase(arg1) && "_".equals(arg2))
		{
			if (clan != null)
			{
				clan.setNotice(arg3);
				player.sendPacket(SystemMessageId.YOUR_CLAN_NOTICE_HAS_BEEN_SAVED);
				return true;
			}
		}
		else if (arg1.equalsIgnoreCase("mail"))
		{
			final int clanId = player.getClanId();
			if (Integer.parseInt(arg2) != clanId)
			{
				return true;
			}
			
			if ((clan == null) || !player.isClanLeader() || (clan.getLevel() < 2))
			{
				return true;
			}
			
			final StringBuilder membersList = new StringBuilder();
			for (ClanMember players : clan.getMembers())
			{
				if (players != null)
				{
					if (!membersList.isEmpty())
					{
						membersList.append(';');
					}
					
					membersList.append(players.getName());
				}
			}
			
			MailBoard.getInstance().sendMail(membersList.toString(), arg4, arg5, player);
			clanHome(player, clanId);
		}
		else if (arg1.equals("-1") && arg2.equals("0"))
		{
			String searchKeyword = arg3;
			String searchType = arg4;
			clanSearch(player, searchType, searchKeyword);
			return true;
		}
		
		return false;
	}
}
