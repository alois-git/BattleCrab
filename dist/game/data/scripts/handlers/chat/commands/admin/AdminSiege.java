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
package handlers.chat.commands.admin;

import java.util.Calendar;
import java.util.StringTokenizer;

import org.l2jmobius.commons.util.StringUtil;
import org.l2jmobius.gameserver.data.sql.ClanHallTable;
import org.l2jmobius.gameserver.data.sql.ClanTable;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.clan.Clan;
import org.l2jmobius.gameserver.entity.residences.ClanHall;
import org.l2jmobius.gameserver.entity.zone.type.ClanHallZone;
import org.l2jmobius.gameserver.handler.IAdminCommandHandler;
import org.l2jmobius.gameserver.managers.CHSiegeManager;
import org.l2jmobius.gameserver.managers.CastleManager;
import org.l2jmobius.gameserver.managers.ClanHallAuctionManager;
import org.l2jmobius.gameserver.mechanics.sevensigns.SevenSigns;
import org.l2jmobius.gameserver.mechanics.siege.Castle;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.SiegableHall;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;

/**
 * This class handles all administrative siege commands.<br>
 * It provides functionality for managing {@code Castle} and {@code SiegableHall} mechanics.
 * @author Zoey76, Skache
 */
public class AdminSiege implements IAdminCommandHandler
{
	private static final String[] ADMIN_COMMANDS =
	{
		// Castle commands
		"admin_siege",
		"admin_add_attacker",
		"admin_add_defender",
		"admin_add_guard",
		"admin_list_siege_clans",
		"admin_clear_siege_list",
		"admin_move_defenders",
		"admin_restore_doors",
		"admin_endsiege",
		"admin_startsiege",
		"admin_setsiegetime",
		"admin_setcastle",
		"admin_removecastle",
		
		// Clan hall commands
		"admin_clanhall",
		"admin_clanhallset",
		"admin_clanhalldel",
		"admin_clanhallopendoors",
		"admin_clanhallclosedoors",
		"admin_clanhallteleportself"
	};
	
	/**
	 * Processes administrative siege and clan hall commands.<br>
	 * Parses the {@code commandValue} to execute specific actions like managing castles or halls.<br>
	 * Validates targets and parameters before applying changes.
	 * @param commandValue The raw command string entered by the administrator.
	 * @param activeChar The {@code Player} object who is executing the command.
	 * @return {@code true} if the command was processed successfully, otherwise {@code false}.
	 */
	@Override
	public boolean onCommand(String commandValue, Player activeChar)
	{
		String command = commandValue;
		final StringTokenizer st = new StringTokenizer(command, " ");
		command = st.nextToken(); // Get actual command
		
		// Get castle
		Castle castle = null;
		ClanHall clanhall = null;
		if (st.hasMoreTokens())
		{
			Player player = null;
			if ((activeChar.getTarget() != null) && activeChar.getTarget().isPlayer())
			{
				player = activeChar.getTarget().asPlayer();
			}
			
			String val = st.nextToken();
			if (command.startsWith("admin_clanhall"))
			{
				if (StringUtil.isNumeric(val))
				{
					clanhall = ClanHallTable.getInstance().getClanHallById(Integer.parseInt(val));
					if (clanhall == null)
					{
						activeChar.sendSysMessage("Clan hall " + val + " does not exist.");
						return false;
					}
					
					Clan clan = null;
					switch (command)
					{
						case "admin_clanhallset":
						{
							if ((player == null) || (player.getClan() == null))
							{
								activeChar.sendPacket(SystemMessageId.INVALID_TARGET);
								return false;
							}
							
							if (clanhall.getOwnerId() > 0)
							{
								activeChar.sendSysMessage("This Clan Hall is not free!");
								return false;
							}
							
							clan = player.getClan();
							if (clan.getHideoutId() > 0)
							{
								activeChar.sendSysMessage("You have already a Clan Hall!");
								return false;
							}
							
							if (!clanhall.isSiegableHall())
							{
								ClanHallTable.getInstance().setOwner(clanhall.getId(), clan);
								if (ClanHallAuctionManager.getInstance().getAuction(clanhall.getId()) != null)
								{
									ClanHallAuctionManager.getInstance().getAuction(clanhall.getId()).deleteAuctionFromDB();
								}
							}
							else
							{
								clanhall.setOwner(clan);
								clan.setHideoutId(clanhall.getId());
							}
							break;
						}
						case "admin_clanhalldel":
						{
							if (!clanhall.isSiegableHall())
							{
								if (!ClanHallTable.getInstance().isFree(clanhall.getId()))
								{
									ClanHallTable.getInstance().setFree(clanhall.getId());
									ClanHallAuctionManager.getInstance().initNPC(clanhall.getId());
								}
								else
								{
									activeChar.sendSysMessage("This Clan Hall is already free!");
								}
							}
							else
							{
								final int oldOwner = clanhall.getOwnerId();
								if (oldOwner > 0)
								{
									clanhall.free();
									clan = ClanTable.getInstance().getClan(oldOwner);
									if (clan != null)
									{
										clan.setHideoutId(0);
										clan.broadcastClanStatus();
									}
								}
							}
							break;
						}
						case "admin_clanhallopendoors":
						{
							clanhall.openCloseDoors(true);
							break;
						}
						case "admin_clanhallclosedoors":
						{
							clanhall.openCloseDoors(false);
							break;
						}
						case "admin_clanhallteleportself":
						{
							final ClanHallZone zone = clanhall.getZone();
							if (zone != null)
							{
								activeChar.teleToLocation(zone.getSpawnLoc(), true);
							}
							break;
						}
						default:
						{
							if (!clanhall.isSiegableHall())
							{
								showClanHallPage(activeChar, clanhall);
							}
							else
							{
								showSiegableHallPage(activeChar, (SiegableHall) clanhall);
							}
							break;
						}
					}
				}
				else
				{
					activeChar.sendSysMessage("Usage: //clanhall <clanHallId>");
				}
			}
			else
			{
				castle = CastleManager.getInstance().getCastle(val);
				if (castle == null)
				{
					activeChar.sendSysMessage("Castle " + val + " does not exist.");
					showCastleSelectPage(activeChar);
					return false;
				}
				
				switch (command)
				{
					case "admin_add_attacker":
					{
						if (player == null)
						{
							activeChar.sendPacket(SystemMessageId.INVALID_TARGET);
						}
						else
						{
							castle.getSiege().registerAttacker(player, true);
						}
						break;
					}
					case "admin_add_defender":
					{
						if (player == null)
						{
							activeChar.sendPacket(SystemMessageId.INVALID_TARGET);
						}
						else
						{
							castle.getSiege().registerDefender(player, true);
						}
						break;
					}
					case "admin_add_guard":
					{
						if (st.hasMoreTokens())
						{
							val = st.nextToken();
							if (StringUtil.isNumeric(val))
							{
								castle.getSiege().getSiegeGuardManager().addSiegeGuard(activeChar, Integer.parseInt(val));
								break;
							}
						}
						
						// If doesn't have more tokens or token is not a number.
						activeChar.sendSysMessage("Usage: //add_guard castle npcId");
						break;
					}
					case "admin_clear_siege_list":
					{
						castle.getSiege().clearSiegeClan();
						break;
					}
					case "admin_endsiege":
					{
						castle.getSiege().endSiege();
						break;
					}
					case "admin_list_siege_clans":
					{
						castle.getSiege().listRegisterClan(activeChar);
						break;
					}
					case "admin_move_defenders":
					{
						activeChar.sendSysMessage("Not implemented yet.");
						break;
					}
					case "admin_setcastle":
					{
						if ((player == null) || (player.getClan() == null))
						{
							activeChar.sendPacket(SystemMessageId.INVALID_TARGET);
						}
						else
						{
							castle.setOwner(player.getClan());
						}
						break;
					}
					case "admin_removecastle":
					{
						final Clan clan = ClanTable.getInstance().getClan(castle.getOwnerId());
						if (clan != null)
						{
							castle.removeOwner(clan);
						}
						else
						{
							activeChar.sendSysMessage("Unable to remove castle.");
						}
						break;
					}
					case "admin_setsiegetime":
					{
						if (st.hasMoreTokens())
						{
							final long currentTime = System.currentTimeMillis();
							final Calendar calendar = Calendar.getInstance();
							calendar.setTimeInMillis(castle.getSiegeDate().getTimeInMillis());
							val = st.nextToken();
							if (!st.hasMoreTokens())
							{
								activeChar.sendSysMessage("Usage: //setsiegetime castle <month|day|hour|min> value");
								return false;
							}
							
							final String amount = st.nextToken();
							if (!StringUtil.isInteger(amount))
							{
								activeChar.sendSysMessage("Usage: //setsiegetime castle <month|day|hour|min> value");
								return false;
							}
							
							if ("month".equals(val))
							{
								final int month = calendar.get(Calendar.MONTH) + Integer.parseInt(amount);
								if ((calendar.getActualMinimum(Calendar.MONTH) > month) || (calendar.getActualMaximum(Calendar.MONTH) < month))
								{
									activeChar.sendSysMessage("Unable to change Siege Date - Incorrect month value only " + calendar.getActualMinimum(Calendar.MONTH) + "-" + calendar.getActualMaximum(Calendar.MONTH) + " is accepted!");
									return false;
								}
								
								calendar.set(Calendar.MONTH, month);
							}
							else if ("day".equals(val))
							{
								final int day = Integer.parseInt(amount);
								if ((calendar.getActualMinimum(Calendar.DAY_OF_MONTH) > day) || (calendar.getActualMaximum(Calendar.DAY_OF_MONTH) < day))
								{
									activeChar.sendSysMessage("Unable to change Siege Date - Incorrect day value only " + calendar.getActualMinimum(Calendar.DAY_OF_MONTH) + "-" + calendar.getActualMaximum(Calendar.DAY_OF_MONTH) + " is accepted!");
									return false;
								}
								
								calendar.set(Calendar.DAY_OF_MONTH, day);
							}
							else if ("hour".equals(val))
							{
								final int hour = Integer.parseInt(amount);
								if ((calendar.getActualMinimum(Calendar.HOUR_OF_DAY) > hour) || (calendar.getActualMaximum(Calendar.HOUR_OF_DAY) < hour))
								{
									activeChar.sendSysMessage("Unable to change Siege Date - Incorrect hour value only " + calendar.getActualMinimum(Calendar.HOUR_OF_DAY) + "-" + calendar.getActualMaximum(Calendar.HOUR_OF_DAY) + " is accepted!");
									return false;
								}
								
								calendar.set(Calendar.HOUR_OF_DAY, hour);
							}
							else if ("min".equals(val))
							{
								final int min = Integer.parseInt(amount);
								if ((calendar.getActualMinimum(Calendar.MINUTE) > min) || (calendar.getActualMaximum(Calendar.MINUTE) < min))
								{
									activeChar.sendSysMessage("Unable to change Siege Date - Incorrect minute value only " + calendar.getActualMinimum(Calendar.MINUTE) + "-" + calendar.getActualMaximum(Calendar.MINUTE) + " is accepted!");
									return false;
								}
								
								calendar.set(Calendar.MINUTE, min);
							}
							else
							{
								activeChar.sendSysMessage("Usage: //setsiegetime castle <month|day|hour|min> value");
								return false;
							}
							
							if (calendar.getTimeInMillis() < currentTime)
							{
								activeChar.sendSysMessage("Unable to change Siege Date");
							}
							else if (calendar.getTimeInMillis() != castle.getSiegeDate().getTimeInMillis())
							{
								castle.getSiegeDate().setTimeInMillis(calendar.getTimeInMillis());
								castle.getSiege().saveSiegeDate();
								activeChar.sendSysMessage("Castle siege time for castle " + castle.getName() + " has been changed.");
							}
						}
						
						showSiegeTimePage(activeChar, castle);
						break;
					}
					case "admin_restore_doors":
					{
						castle.restoreDoors();
						break;
					}
					case "admin_startsiege":
					{
						castle.getSiege().startSiege();
						break;
					}
					default:
					{
						showSiegePage(activeChar, castle.getName());
						break;
					}
				}
			}
		}
		else
		{
			showCastleSelectPage(activeChar);
		}
		
		return true;
	}
	
	/**
	 * Displays the castle selection page to the administrator.<br>
	 * This method generates an {@code NpcHtmlMessage} containing lists of castles, siegable halls, and clan halls.<br>
	 * It sends the populated HTML packet to the specified player.
	 * @param player The {@code Player} who will receive the selection page.
	 */
	private void showCastleSelectPage(Player player)
	{
		int i = 0;
		final NpcHtmlMessage adminReply = new NpcHtmlMessage();
		adminReply.setFile(player, "data/html/admin/castles.htm");
		final StringBuilder cList = new StringBuilder(500);
		for (Castle castle : CastleManager.getInstance().getCastles())
		{
			if (castle != null)
			{
				final String name = castle.getName();
				cList.append("<td fixwidth=90><a action=\"bypass admin_siege " + name + "\">" + name + "</a></td>");
				i++;
			}
			
			if (i > 2)
			{
				cList.append("</tr><tr>");
				i = 0;
			}
		}
		
		adminReply.replace("%castles%", cList.toString());
		cList.setLength(0);
		i = 0;
		for (SiegableHall hall : CHSiegeManager.getInstance().getConquerableHalls().values())
		{
			if (hall != null)
			{
				cList.append("<td fixwidth=90><a action=\"bypass admin_chsiege_siegablehall " + hall.getId() + "\">" + hall.getName() + "</a></td>");
				i++;
			}
			
			if (i > 1)
			{
				cList.append("</tr><tr>");
				i = 0;
			}
		}
		
		adminReply.replace("%siegableHalls%", cList.toString());
		cList.setLength(0);
		i = 0;
		for (ClanHall clanhall : ClanHallTable.getInstance().getClanHalls().values())
		{
			if (clanhall != null)
			{
				cList.append("<td fixwidth=134><a action=\"bypass admin_clanhall " + clanhall.getId() + "\">" + clanhall.getName() + "</a></td>");
				i++;
			}
			
			if (i > 1)
			{
				cList.append("</tr><tr>");
				i = 0;
			}
		}
		
		adminReply.replace("%clanhalls%", cList.toString());
		cList.setLength(0);
		i = 0;
		for (ClanHall clanhall : ClanHallTable.getInstance().getFreeClanHalls().values())
		{
			if (clanhall != null)
			{
				cList.append("<td fixwidth=134><a action=\"bypass admin_clanhall " + clanhall.getId() + "\">" + clanhall.getName() + "</a></td>");
				i++;
			}
			
			if (i > 1)
			{
				cList.append("</tr><tr>");
				i = 0;
			}
		}
		
		adminReply.replace("%freeclanhalls%", cList.toString());
		player.sendPacket(adminReply);
	}
	
	/**
	 * Displays the siege information page to a specific player.<br>
	 * It sends an HTML message containing the name of the selected castle.
	 * @param player The {@code Player} who will receive the message.
	 * @param castleName The name of the castle to display on the page.
	 */
	private void showSiegePage(Player player, String castleName)
	{
		final NpcHtmlMessage adminReply = new NpcHtmlMessage();
		adminReply.setFile(player, "data/html/admin/castle.htm");
		adminReply.replace("%castleName%", castleName);
		player.sendPacket(adminReply);
	}
	
	/**
	 * Displays the siege time information page to a specific player.<br>
	 * This method sends an {@code NpcHtmlMessage} containing the castle name and dates.<br>
	 * It calculates the next Saturday and Sunday dates for display purposes.
	 * @param player The {@code Player} who will receive the HTML message.
	 * @param castle The {@code Castle} object used to retrieve siege data.
	 */
	private void showSiegeTimePage(Player player, Castle castle)
	{
		final NpcHtmlMessage adminReply = new NpcHtmlMessage();
		adminReply.setFile(player, "data/html/admin/castlesiegetime.htm");
		adminReply.replace("%castleName%", castle.getName());
		adminReply.replace("%time%", castle.getSiegeDate().getTime().toString());
		final Calendar newDay = Calendar.getInstance();
		boolean isSunday = false;
		if (newDay.get(Calendar.DAY_OF_WEEK) == Calendar.SUNDAY)
		{
			isSunday = true;
		}
		else
		{
			newDay.set(Calendar.DAY_OF_WEEK, Calendar.SATURDAY);
		}
		
		if (!SevenSigns.getInstance().isDateInSealValidPeriod(newDay))
		{
			newDay.add(Calendar.DAY_OF_MONTH, 7);
		}
		
		if (isSunday)
		{
			adminReply.replace("%sundaylink%", String.valueOf(newDay.get(Calendar.DAY_OF_YEAR)));
			adminReply.replace("%sunday%", newDay.get(Calendar.MONTH) + "/" + newDay.get(Calendar.DAY_OF_MONTH));
			newDay.add(Calendar.DAY_OF_MONTH, 13);
			adminReply.replace("%saturdaylink%", String.valueOf(newDay.get(Calendar.DAY_OF_YEAR)));
			adminReply.replace("%saturday%", newDay.get(Calendar.MONTH) + "/" + newDay.get(Calendar.DAY_OF_MONTH));
		}
		else
		{
			adminReply.replace("%saturdaylink%", String.valueOf(newDay.get(Calendar.DAY_OF_YEAR)));
			adminReply.replace("%saturday%", newDay.get(Calendar.MONTH) + "/" + newDay.get(Calendar.DAY_OF_MONTH));
			newDay.add(Calendar.DAY_OF_MONTH, 1);
			adminReply.replace("%sundaylink%", String.valueOf(newDay.get(Calendar.DAY_OF_YEAR)));
			adminReply.replace("%sunday%", newDay.get(Calendar.MONTH) + "/" + newDay.get(Calendar.DAY_OF_MONTH));
		}
		
		player.sendPacket(adminReply);
	}
	
	/**
	 * Displays the clan hall information page to a specific player.<br>
	 * This method sends an {@code NpcHtmlMessage} containing details about the {@code ClanHall}.<br>
	 * It replaces placeholders with the hall name, ID, and owner name.
	 * @param player The {@code Player} who will view the page.
	 * @param clanhall The {@code ClanHall} object to display information for.
	 */
	private void showClanHallPage(Player player, ClanHall clanhall)
	{
		final NpcHtmlMessage adminReply = new NpcHtmlMessage();
		adminReply.setFile(player, "data/html/admin/clanhall.htm");
		adminReply.replace("%clanhallName%", clanhall.getName());
		adminReply.replace("%clanhallId%", String.valueOf(clanhall.getId()));
		final Clan owner = ClanTable.getInstance().getClan(clanhall.getOwnerId());
		adminReply.replace("%clanhallOwner%", (owner == null) ? "None" : owner.getName());
		player.sendPacket(adminReply);
	}
	
	/**
	 * Displays the admin page for a specific {@code SiegableHall}.<br>
	 * This method sends an HTML message to the player containing hall details.<br>
	 * It replaces placeholders with the hall ID, name, and owner information.
	 * @param player The {@code Player} who will receive the HTML message.
	 * @param hall The {@code SiegableHall} object containing the data to display.
	 */
	private void showSiegableHallPage(Player player, SiegableHall hall)
	{
		final NpcHtmlMessage msg = new NpcHtmlMessage();
		msg.setFile(null, "data/html/admin/siegablehall.htm");
		msg.replace("%clanhallId%", String.valueOf(hall.getId()));
		msg.replace("%clanhallName%", hall.getName());
		if (hall.getOwnerId() > 0)
		{
			final Clan owner = ClanTable.getInstance().getClan(hall.getOwnerId());
			msg.replace("%clanhallOwner%", (owner != null) ? owner.getName() : "No Owner");
		}
		else
		{
			msg.replace("%clanhallOwner%", "No Owner");
		}
		
		player.sendPacket(msg);
	}
	
	/**
	 * Retrieves the list of available admin siege commands.<br>
	 * This method returns all registered command strings for this handler.
	 * @return an array of {@code String} containing all valid commands.
	 */
	@Override
	public String[] getCommandList()
	{
		return ADMIN_COMMANDS;
	}
}
