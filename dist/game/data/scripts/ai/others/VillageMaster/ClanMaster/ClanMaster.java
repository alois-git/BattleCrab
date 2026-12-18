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
package ai.others.VillageMaster.ClanMaster;

import java.util.HashMap;
import java.util.Map;

import org.l2jmobius.commons.util.StringUtil;
import org.l2jmobius.gameserver.config.PlayerConfig;
import org.l2jmobius.gameserver.config.ServerConfig;
import org.l2jmobius.gameserver.data.sql.ClanTable;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.instance.Folk;
import org.l2jmobius.gameserver.entity.clan.Clan;
import org.l2jmobius.gameserver.entity.clan.Clan.SubPledge;
import org.l2jmobius.gameserver.entity.clan.ClanMember;
import org.l2jmobius.gameserver.entity.zone.ZoneId;
import org.l2jmobius.gameserver.managers.CastleManager;
import org.l2jmobius.gameserver.managers.SiegeManager;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.siege.Castle;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.serverpackets.MagicSkillLaunched;
import org.l2jmobius.gameserver.network.serverpackets.MagicSkillUse;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;
import org.l2jmobius.gameserver.network.serverpackets.SystemMessage;

/**
 * This class handles the logic for the {@code ClanMaster} NPC script.<br>
 * It manages interactions related to clan membership and player actions within a village.<br>
 * It extends the base {@code Script} class to provide specific behaviors for this entity.
 * @author UnAfraid, Mobius
 */
public class ClanMaster extends Script
{
	// @formatter:off
	private static final int[] NPCS =
	{
		30026,30031,30037,30066,30070,30109,30115,30120,30154,30174,
		30175,30176,30187,30191,30195,30288,30289,30290,30297,30358,
		30373,30462,30474,30498,30499,30500,30503,30504,30505,30508,
		30511,30512,30513,30520,30525,30565,30594,30595,30676,30677,
		30681,30685,30687,30689,30694,30699,30704,30845,30847,30849,
		30854,30857,30862,30865,30894,30897,30900,30905,30910,30913,
		31269,31272,31276,31279,31285,31288,31314,31317,31321,31324,
		31326,31328,31331,31334,31336,31755,31958,31961,31965,31968,
		31974,31977,31996,32092,32093,32094,32095,32096,32097,32098,
	};
	// @formatter:on
	private static final Map<String, String> LEADER_REQUIRED = new HashMap<>();
	static
	{
		LEADER_REQUIRED.put("9000-03.htm", "9000-03-no.htm");
		LEADER_REQUIRED.put("9000-04.htm", "9000-04-no.htm");
		LEADER_REQUIRED.put("9000-05.htm", "9000-05-no.htm");
		LEADER_REQUIRED.put("9000-07.htm", "9000-07-no.htm");
		LEADER_REQUIRED.put("9000-12a.htm", "9000-07-no.htm");
		LEADER_REQUIRED.put("9000-12b.htm", "9000-07-no.htm");
		LEADER_REQUIRED.put("9000-13a.htm", "9000-07-no.htm");
		LEADER_REQUIRED.put("9000-13b.htm", "9000-07-no.htm");
		LEADER_REQUIRED.put("9000-14a.htm", "9000-07-no.htm");
		LEADER_REQUIRED.put("9000-14b.htm", "9000-07-no.htm");
		LEADER_REQUIRED.put("9000-15.htm", "9000-07-no.htm");
	}
	
	/**
	 * Private constructor for the {@code ClanMaster} class.<br>
	 * This constructor initializes the script by registering NPCs and talk IDs.
	 */
	private ClanMaster()
	{
		addStartNpc(NPCS);
		addTalkId(NPCS);
	}
	
	/**
	 * Handles specific events triggered by the {@code ClanMaster}.<br>
	 * Clan commands such as creation, dissolution and leader change are processed first.<br>
	 * This method checks if a player has the required permissions for an action.<br>
	 * It returns a custom message if the player is not a clan leader.
	 * @param event The name of the event being triggered.
	 * @param npc The {@code Npc} instance involved in the event.
	 * @param player The {@code Player} instance performing the action.
	 * @return A string message to be displayed to the player.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		final String[] commandStr = event.split(" ");
		final String cmdParams = commandStr.length >= 2 ? commandStr[1] : "";
		final String cmdParams2 = commandStr.length >= 3 ? commandStr[2] : "";
		switch (commandStr[0])
		{
			case "create_clan":
			{
				if (cmdParams.isEmpty())
				{
					player.sendPacket(SystemMessageId.PLEASE_CREATE_YOUR_CLAN_NAME);
					return null;
				}
				
				if (!cmdParams2.isEmpty() || !isValidName(cmdParams))
				{
					player.sendPacket(SystemMessageId.CLAN_NAME_IS_INVALID);
					return null;
				}
				
				ClanTable.getInstance().createClan(player, cmdParams);
				return null;
			}
			case "create_academy":
			{
				if (cmdParams.isEmpty())
				{
					player.sendPacket(SystemMessageId.PLEASE_ENTER_THE_NAME_OF_THE_CLAN_ACADEMY);
					return null;
				}
				
				createSubPledge(player, cmdParams, null, Clan.SUBUNIT_ACADEMY, 5);
				return null;
			}
			case "rename_pledge":
			{
				if (cmdParams.isEmpty() || cmdParams2.isEmpty())
				{
					return null;
				}
				
				renameSubPledge(player, Integer.parseInt(cmdParams), cmdParams2);
				return null;
			}
			case "create_royal":
			{
				if (cmdParams.isEmpty())
				{
					return null;
				}
				
				createSubPledge(player, cmdParams, cmdParams2, Clan.SUBUNIT_ROYAL1, 6);
				return null;
			}
			case "create_knight":
			{
				if (cmdParams.isEmpty())
				{
					return null;
				}
				
				createSubPledge(player, cmdParams, cmdParams2, Clan.SUBUNIT_KNIGHT1, 7);
				return null;
			}
			case "assign_subpl_leader":
			{
				if (cmdParams.isEmpty())
				{
					return null;
				}
				
				assignSubPledgeLeader(player, cmdParams, cmdParams2);
				return null;
			}
			case "dissolve_clan":
			{
				dissolveClan(player, player.getClanId());
				return null;
			}
			case "change_clan_leader":
			{
				if (cmdParams.isEmpty())
				{
					return null;
				}
				
				if (!player.isClanLeader())
				{
					player.sendPacket(SystemMessageId.YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT);
					return null;
				}
				
				if (player.getName().equalsIgnoreCase(cmdParams))
				{
					return null;
				}
				
				final Clan clan = player.getClan();
				final ClanMember member = clan.getClanMember(cmdParams);
				if (member == null)
				{
					final SystemMessage sm = new SystemMessage(SystemMessageId.S1_DOES_NOT_EXIST);
					sm.addString(cmdParams);
					player.sendPacket(sm);
					return null;
				}
				
				if (!member.isOnline())
				{
					player.sendPacket(SystemMessageId.THAT_PLAYER_IS_NOT_CURRENTLY_ONLINE);
					return null;
				}
				
				// To avoid clans with null clan leader, academy members shouldn't be eligible for clan leader.
				if (member.getPlayer().isAcademyMember())
				{
					player.sendPacket(SystemMessageId.THAT_PRIVILEGE_CANNOT_BE_GRANTED_TO_A_CLAN_ACADEMY_MEMBER);
					return null;
				}
				
				if (PlayerConfig.ALT_CLAN_LEADER_INSTANT_ACTIVATION)
				{
					clan.setNewLeader(member);
				}
				else
				{
					final NpcHtmlMessage msg = new NpcHtmlMessage(npc.getObjectId());
					if (clan.getNewLeaderId() == 0)
					{
						clan.setNewLeaderId(member.getObjectId(), true);
						msg.setFile(player, "data/scripts/ai/others/VillageMaster/ClanMaster/9000-07-success.htm");
					}
					else
					{
						msg.setFile(player, "data/scripts/ai/others/VillageMaster/ClanMaster/9000-07-in-progress.htm");
					}
					
					player.sendPacket(msg);
				}
				
				return null;
			}
			case "cancel_clan_leader_change":
			{
				if (!player.isClanLeader())
				{
					player.sendPacket(SystemMessageId.YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT);
					return null;
				}
				
				final Clan clan = player.getClan();
				final NpcHtmlMessage msg = new NpcHtmlMessage(npc.getObjectId());
				if (clan.getNewLeaderId() != 0)
				{
					clan.setNewLeaderId(0, true);
					msg.setFile(player, "data/scripts/ai/others/VillageMaster/ClanMaster/9000-07-canceled.htm");
				}
				else
				{
					msg.setHtml("<html><body>You don't have clan leader delegation applications submitted yet!</body></html>");
				}
				
				player.sendPacket(msg);
				return null;
			}
			case "recover_clan":
			{
				recoverClan(player, player.getClanId());
				return null;
			}
			case "increase_clan_level":
			{
				if (player.getClan().levelUpClan(player))
				{
					player.broadcastSkillPacket(new MagicSkillUse(player, 5103, 1, 0, 0), player);
					player.broadcastSkillPacket(new MagicSkillLaunched(player, 5103, 1), player);
				}
				
				return null;
			}
			case "learn_clan_skills":
			{
				Folk.showPledgeSkillList(player);
				return null;
			}
			default:
			{
				break;
			}
		}
		
		if (LEADER_REQUIRED.containsKey(event) && !player.isClanLeader())
		{
			return LEADER_REQUIRED.get(event);
		}
		
		return event;
	}
	
	/**
	 * Handles the interaction when a player talks to a specific {@code Npc}.<br>
	 * It returns the path to the HTML file that should be displayed.
	 * @param npc The {@code Npc} being interacted with.
	 * @param talker The {@code Player} who initiated the conversation.
	 * @return A {@code String} representing the name of the HTML file to show.
	 */
	@Override
	public String onTalk(Npc npc, Player talker)
	{
		return "9000-01.htm";
	}
	
	/**
	 * Dissolves the clan for the specified player.<br>
	 * This method checks if the leader is authorized and if the clan meets all requirements to be disbanded.<br>
	 * If successful, it schedules the removal of the clan from the database and applies an experience penalty.
	 * @param player The {@code Player} who is attempting to dissolve the clan.
	 * @param clanId The unique identifier for the clan to be dissolved.
	 */
	private void dissolveClan(Player player, int clanId)
	{
		if (!player.isClanLeader())
		{
			player.sendPacket(SystemMessageId.YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT);
			return;
		}
		
		final Clan clan = player.getClan();
		if (clan.getAllyId() != 0)
		{
			player.sendPacket(SystemMessageId.YOU_CANNOT_DISPERSE_THE_CLANS_IN_YOUR_ALLIANCE);
			return;
		}
		
		if (clan.isAtWar())
		{
			player.sendPacket(SystemMessageId.YOU_CANNOT_DISSOLVE_A_CLAN_WHILE_ENGAGED_IN_A_WAR);
			return;
		}
		
		if ((clan.getCastleId() != 0) || (clan.getHideoutId() != 0))
		{
			player.sendPacket(SystemMessageId.YOU_CANNOT_DISSOLVE_A_CLAN_WHILE_OWNING_A_CLAN_HALL_OR_CASTLE);
			return;
		}
		
		for (Castle castle : CastleManager.getInstance().getCastles())
		{
			if (SiegeManager.getInstance().checkIsRegistered(clan, castle.getResidenceId()))
			{
				player.sendPacket(SystemMessageId.YOU_CANNOT_DISSOLVE_A_CLAN_DURING_A_SIEGE_OR_WHILE_PROTECTING_A_CASTLE);
				return;
			}
		}
		
		if (player.isInsideZone(ZoneId.SIEGE))
		{
			player.sendPacket(SystemMessageId.YOU_CANNOT_DISSOLVE_A_CLAN_DURING_A_SIEGE_OR_WHILE_PROTECTING_A_CASTLE);
			return;
		}
		
		if (clan.getDissolvingExpiryTime() > System.currentTimeMillis())
		{
			player.sendPacket(SystemMessageId.YOU_HAVE_ALREADY_REQUESTED_THE_DISSOLUTION_OF_YOUR_CLAN);
			return;
		}
		
		clan.setDissolvingExpiryTime(System.currentTimeMillis() + (PlayerConfig.ALT_CLAN_DISSOLVE_DAYS * 86400000)); // 24*60*60*1000 = 86400000
		clan.updateClanInDB();
		
		// The clan leader should take the XP penalty of a full death.
		player.calculateDeathExpPenalty(null, false);
		ClanTable.getInstance().scheduleRemoveClan(clan.getId());
	}
	
	/**
	 * Cancels the dissolution process for a specific clan.<br>
	 * This method checks if the {@code Player} is the leader before proceeding.<br>
	 * It resets the expiry time and updates the database record.
	 * @param player The {@code Player} attempting to recover the clan.
	 * @param clanId The unique identifier of the clan to be recovered.
	 */
	private void recoverClan(Player player, int clanId)
	{
		if (!player.isClanLeader())
		{
			player.sendPacket(SystemMessageId.YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT);
			return;
		}
		
		final Clan clan = player.getClan();
		if (clan.getDissolvingExpiryTime() == 0)
		{
			player.sendPacket(SystemMessageId.THERE_ARE_NO_REQUESTS_TO_DISPERSE);
			return;
		}
		
		clan.setDissolvingExpiryTime(0);
		clan.updateClanInDB();
	}
	
	/**
	 * Creates a new sub-pledge for the player's clan.<br>
	 * This method validates the requirements such as clan level and name availability.<br>
	 * It also handles the assignment of a leader if required by the pledge type.
	 * @param player The {@code Player} attempting to create the sub-pledge.
	 * @param clanName The desired name for the new sub-pledge.
	 * @param leaderName The name of the member who will lead the sub-pledge.
	 * @param pledgeType The type of sub-pledge being created.
	 * @param minClanLvl The minimum clan level required to create this sub-pledge.
	 */
	private void createSubPledge(Player player, String clanName, String leaderName, int pledgeType, int minClanLvl)
	{
		if (!player.isClanLeader())
		{
			player.sendPacket(SystemMessageId.YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT);
			return;
		}
		
		final Clan clan = player.getClan();
		if (clan.getLevel() < minClanLvl)
		{
			if (pledgeType == Clan.SUBUNIT_ACADEMY)
			{
				player.sendPacket(SystemMessageId.TO_ESTABLISH_A_CLAN_ACADEMY_YOUR_CLAN_MUST_BE_LEVEL_5_OR_HIGHER);
			}
			else
			{
				player.sendPacket(SystemMessageId.THE_CONDITIONS_NECESSARY_TO_CREATE_A_MILITARY_UNIT_HAVE_NOT_BEEN_MET);
			}
			
			return;
		}
		
		final int clanNameLength = clanName.length();
		if (!StringUtil.isAlphaNumeric(clanName) || !isValidName(clanName) || (2 > clanNameLength))
		{
			player.sendPacket(SystemMessageId.CLAN_NAME_IS_INVALID);
			return;
		}
		
		if (clanNameLength > 16)
		{
			player.sendPacket(SystemMessageId.CLAN_NAME_S_LENGTH_IS_INCORRECT);
			return;
		}
		
		for (Clan tempClan : ClanTable.getInstance().getClans())
		{
			if (tempClan.getSubPledge(clanName) != null)
			{
				if (pledgeType == Clan.SUBUNIT_ACADEMY)
				{
					final SystemMessage sm = new SystemMessage(SystemMessageId.S1_ALREADY_EXISTS);
					sm.addString(clanName);
					player.sendPacket(sm);
				}
				else
				{
					player.sendPacket(SystemMessageId.ANOTHER_MILITARY_UNIT_IS_ALREADY_USING_THAT_NAME_PLEASE_ENTER_A_DIFFERENT_NAME);
				}
				
				return;
			}
		}
		
		if (pledgeType != Clan.SUBUNIT_ACADEMY)
		{
			final ClanMember member = clan.getClanMember(leaderName);
			if ((member == null) || (member.getPledgeType() != 0) || (clan.getLeaderSubPledge(member.getObjectId()) > 0))
			{
				if (pledgeType >= Clan.SUBUNIT_KNIGHT1)
				{
					player.sendPacket(SystemMessageId.THE_CAPTAIN_OF_THE_ORDER_OF_KNIGHTS_CANNOT_BE_APPOINTED);
				}
				else if (pledgeType >= Clan.SUBUNIT_ROYAL1)
				{
					player.sendPacket(SystemMessageId.THE_CAPTAIN_OF_THE_ROYAL_GUARD_CANNOT_BE_APPOINTED);
				}
				
				return;
			}
		}
		
		final int leaderId = pledgeType != Clan.SUBUNIT_ACADEMY ? clan.getClanMember(leaderName).getObjectId() : 0;
		if (clan.createSubPledge(player, pledgeType, leaderId, clanName) == null)
		{
			return;
		}
		
		SystemMessage sm;
		final String clanNameStr = clan.getName();
		if (pledgeType == Clan.SUBUNIT_ACADEMY)
		{
			sm = new SystemMessage(SystemMessageId.CONGRATULATIONS_THE_S1_S_CLAN_ACADEMY_HAS_BEEN_CREATED);
			sm.addString(clanNameStr);
		}
		else if (pledgeType >= Clan.SUBUNIT_KNIGHT1)
		{
			sm = new SystemMessage(SystemMessageId.THE_KNIGHTS_OF_S1_HAVE_BEEN_CREATED);
			sm.addString(clanNameStr);
		}
		else if (pledgeType >= Clan.SUBUNIT_ROYAL1)
		{
			sm = new SystemMessage(SystemMessageId.THE_ROYAL_GUARD_OF_S1_HAVE_BEEN_CREATED);
			sm.addString(clanNameStr);
		}
		else
		{
			sm = new SystemMessage(SystemMessageId.YOUR_CLAN_HAS_BEEN_CREATED);
		}
		
		player.sendPacket(sm);
		
		if (pledgeType != Clan.SUBUNIT_ACADEMY)
		{
			final ClanMember leaderSubPledge = clan.getClanMember(leaderName);
			final Player leaderPlayer = leaderSubPledge.getPlayer();
			if (leaderPlayer != null)
			{
				leaderPlayer.setPledgeClass(ClanMember.calculatePledgeClass(leaderPlayer));
				leaderPlayer.updateUserInfo();
			}
		}
	}
	
	/**
	 * Renames a specific sub-pledge for the player's clan.<br>
	 * This method checks if the {@code Player} is a leader and validates the new name.<br>
	 * It updates the database and broadcasts the change to other members.
	 * @param player The {@code Player} attempting to rename the pledge.
	 * @param pledgeType The unique identifier for the sub-pledge type.
	 * @param pledgeName The new name to assign to the sub-pledge.
	 */
	private void renameSubPledge(Player player, int pledgeType, String pledgeName)
	{
		if (!player.isClanLeader())
		{
			player.sendPacket(SystemMessageId.YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT);
			return;
		}
		
		final SubPledge subPledge = player.getClan().getSubPledge(pledgeType);
		if (subPledge == null)
		{
			player.sendMessage("Pledge don't exists.");
			return;
		}
		
		final int pledgeNameLength = pledgeName.length();
		if (!StringUtil.isAlphaNumeric(pledgeName) || !isValidName(pledgeName) || (2 > pledgeNameLength))
		{
			player.sendPacket(SystemMessageId.CLAN_NAME_IS_INVALID);
			return;
		}
		
		if (pledgeNameLength > 16)
		{
			player.sendPacket(SystemMessageId.CLAN_NAME_S_LENGTH_IS_INCORRECT);
			return;
		}
		
		subPledge.setName(pledgeName);
		final Clan clan = player.getClan();
		clan.updateSubPledgeInDB(subPledge.getId());
		clan.broadcastClanStatus();
		player.sendMessage("Pledge name changed.");
	}
	
	/**
	 * Assigns a new leader to a specific sub-pledge within a clan.<br>
	 * This method validates the player's authority and the target member's eligibility.<br>
	 * It updates the database and broadcasts the change to all online members.
	 * @param player The {@code Player} who is performing the assignment action.
	 * @param clanName The name of the sub-pledge being modified.
	 * @param leaderName The name of the member to be appointed as the new leader.
	 */
	private void assignSubPledgeLeader(Player player, String clanName, String leaderName)
	{
		if (!player.isClanLeader())
		{
			player.sendPacket(SystemMessageId.YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT);
			return;
		}
		
		if (leaderName.length() > 16)
		{
			player.sendPacket(SystemMessageId.YOUR_TITLE_CANNOT_EXCEED_16_CHARACTERS_IN_LENGTH_PLEASE_TRY_AGAIN);
			return;
		}
		
		if (player.getName().equals(leaderName))
		{
			player.sendPacket(SystemMessageId.THE_CAPTAIN_OF_THE_ROYAL_GUARD_CANNOT_BE_APPOINTED);
			return;
		}
		
		final SubPledge subPledge = player.getClan().getSubPledge(clanName);
		if ((subPledge == null) || (subPledge.getId() == Clan.SUBUNIT_ACADEMY))
		{
			player.sendPacket(SystemMessageId.CLAN_NAME_IS_INVALID);
			return;
		}
		
		final Clan clan = player.getClan();
		final ClanMember member = clan.getClanMember(leaderName);
		if ((member == null) || (member.getPledgeType() != 0) || (clan.getLeaderSubPledge(member.getObjectId()) > 0))
		{
			final int subPledgeId = subPledge.getId();
			if (subPledgeId >= Clan.SUBUNIT_KNIGHT1)
			{
				player.sendPacket(SystemMessageId.THE_CAPTAIN_OF_THE_ORDER_OF_KNIGHTS_CANNOT_BE_APPOINTED);
			}
			else if (subPledgeId >= Clan.SUBUNIT_ROYAL1)
			{
				player.sendPacket(SystemMessageId.THE_CAPTAIN_OF_THE_ROYAL_GUARD_CANNOT_BE_APPOINTED);
			}
			return;
		}
		
		subPledge.setLeaderId(member.getObjectId());
		clan.updateSubPledgeInDB(subPledge.getId());
		
		final Player leaderPlayer = member.getPlayer();
		if (leaderPlayer != null)
		{
			leaderPlayer.setPledgeClass(ClanMember.calculatePledgeClass(leaderPlayer));
			leaderPlayer.updateUserInfo();
		}
		
		clan.broadcastClanStatus();
		final SystemMessage sm = new SystemMessage(SystemMessageId.S1_HAS_BEEN_SELECTED_AS_THE_CAPTAIN_OF_S2);
		sm.addString(leaderName);
		sm.addString(clanName);
		clan.broadcastToOnlineMembers(sm);
	}
	
	/**
	 * Checks if the provided name follows the allowed format.<br>
	 * It validates the string against the pattern defined in {@code ServerConfig}.
	 * @param name The name to validate.
	 * @return {@code true} if the name is valid, {@code false} otherwise.
	 */
	private static boolean isValidName(String name)
	{
		return ServerConfig.CLAN_NAME_TEMPLATE_PATTERN.matcher(name).matches();
	}
	
	/**
	 * This is the entry point for the {@code ClanMaster} class.<br>
	 * It initializes a new instance of the {@code ClanMaster} script.
	 * @param args The command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new ClanMaster();
	}
}
