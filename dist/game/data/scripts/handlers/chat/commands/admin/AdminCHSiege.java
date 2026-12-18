/*
 * This file is part of the L2J Mobius project.
 * 
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 * 
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU
 * General Public License for more details.
 * 
 * You should have received a copy of the GNU General Public License
 * along with this program. If not, see <http://www.gnu.org/licenses/>.
 */
package handlers.chat.commands.admin;

import java.util.Calendar;
import java.util.logging.Logger;

import org.l2jmobius.gameserver.config.DevelopmentConfig;
import org.l2jmobius.gameserver.data.sql.ClanTable;
import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.clan.Clan;
import org.l2jmobius.gameserver.handler.IAdminCommandHandler;
import org.l2jmobius.gameserver.managers.CHSiegeManager;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.ClanHallSiegeEngine;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.SiegableHall;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;
import org.l2jmobius.gameserver.network.serverpackets.SiegeInfo;

/**
 * Handles administrative commands for managing Clan Hall Sieges.<br>
 * This class allows administrators to interact with {@code CHSiegeManager} and {@code SiegableHall} objects.
 * @author BiggBoss
 */
public class AdminCHSiege implements IAdminCommandHandler
{
	private static final Logger LOGGER = Logger.getLogger(AdminCHSiege.class.getName());
	
	private static final String[] COMMANDS =
	{
		"admin_chsiege_siegablehall",
		"admin_chsiege_startSiege",
		"admin_chsiege_endsSiege",
		"admin_chsiege_setSiegeDate",
		"admin_chsiege_addAttacker",
		"admin_chsiege_removeAttacker",
		"admin_chsiege_clearAttackers",
		"admin_chsiege_listAttackers",
		"admin_chsiege_forwardSiege"
	};
	
	/**
	 * Retrieves the list of available admin commands.<br>
	 * This method returns all valid command strings for this handler.
	 * @return an array of {@code String} containing the command names.
	 */
	@Override
	public String[] getCommandList()
	{
		return COMMANDS;
	}
	
	/**
	 * Processes administrative commands related to Clan Hall Sieges.<br>
	 * This method handles actions such as starting or ending sieges and managing attackers.<br>
	 * It validates the provided hall ID and checks for specific siege states before execution.
	 * @param command The full command string including arguments.
	 * @param activeChar The {@code Player} who executed the command.
	 * @return Always returns {@code false}.
	 */
	@Override
	public boolean onCommand(String command, Player activeChar)
	{
		final String[] split = command.split(" ");
		SiegableHall hall = null;
		if (DevelopmentConfig.NO_QUESTS)
		{
			activeChar.sendSysMessage("AltDevNoQuests = true; Clan Hall Sieges are disabled!");
			return false;
		}
		
		if (split.length < 2)
		{
			activeChar.sendSysMessage("You have to specify the hall id at least");
			return false;
		}
		
		hall = getHall(split[1], activeChar);
		if (hall == null)
		{
			activeChar.sendSysMessage("Could not find he desired siegable hall (" + split[1] + ")");
			return false;
		}
		
		final ClanHallSiegeEngine siege = hall.getSiege();
		if (siege == null)
		{
			activeChar.sendSysMessage("The given hall does not have any attached siege!");
			return false;
		}
		
		if (split[0].equals(COMMANDS[1]))
		{
			if (hall.isInSiege())
			{
				activeChar.sendSysMessage("The requested clan hall is alredy in siege!");
			}
			else
			{
				final Clan owner = ClanTable.getInstance().getClan(hall.getOwnerId());
				if (owner != null)
				{
					hall.free();
					owner.setHideoutId(0);
					hall.addAttacker(owner);
				}
				
				siege.startSiege();
			}
		}
		else if (split[0].equals(COMMANDS[2]))
		{
			if (!hall.isInSiege())
			{
				activeChar.sendSysMessage("The requested clan hall is not in siege!");
			}
			else
			{
				siege.endSiege();
			}
		}
		else if (split[0].equals(COMMANDS[3]))
		{
			if (!hall.isRegistering())
			{
				activeChar.sendSysMessage("Cannot change siege date while hall is in siege");
			}
			else if (split.length < 3)
			{
				activeChar.sendSysMessage("The date format is incorrect. Try again.");
			}
			else
			{
				final String[] rawDate = split[2].split(";");
				if (rawDate.length < 2)
				{
					activeChar.sendSysMessage("You have to specify this format DD-MM-YYYY;HH:MM");
				}
				else
				{
					final String[] day = rawDate[0].split("-");
					final String[] hour = rawDate[1].split(":");
					if ((day.length < 3) || (hour.length < 2))
					{
						activeChar.sendSysMessage("Incomplete day, hour or both!");
					}
					else
					{
						final int d = parseInt(day[0]);
						final int month = parseInt(day[1]) - 1;
						final int year = parseInt(day[2]);
						final int h = parseInt(hour[0]);
						final int min = parseInt(hour[1]);
						if (((month == 2) && (d > 28)) || (d > 31) || (d <= 0) || (month <= 0) || (month > 12) || (year < Calendar.getInstance().get(Calendar.YEAR)))
						{
							activeChar.sendSysMessage("Wrong day/month/year gave!");
						}
						else if ((h <= 0) || (h > 24) || (min < 0) || (min >= 60))
						{
							activeChar.sendSysMessage("Wrong hour/minutes gave!");
						}
						else
						{
							final Calendar c = Calendar.getInstance();
							c.set(Calendar.YEAR, year);
							c.set(Calendar.MONTH, month);
							c.set(Calendar.DAY_OF_MONTH, d);
							c.set(Calendar.HOUR_OF_DAY, h);
							c.set(Calendar.MINUTE, min);
							c.set(Calendar.SECOND, 0);
							if (c.getTimeInMillis() > System.currentTimeMillis())
							{
								activeChar.sendMessage(hall.getName() + " siege: " + c.getTime());
								hall.setNextSiegeDate(c.getTimeInMillis());
								siege.updateSiege();
								hall.updateDb();
							}
							else
							{
								activeChar.sendSysMessage("The given time is in the past!");
							}
						}
					}
				}
			}
		}
		else if (split[0].equals(COMMANDS[4]))
		{
			if (hall.isInSiege())
			{
				activeChar.sendSysMessage("The clan hall is in siege, cannot add attackers now.");
				return false;
			}
			
			Clan attacker = null;
			if (split.length < 3)
			{
				final WorldObject rawTarget = activeChar.getTarget();
				Player target = null;
				if (rawTarget == null)
				{
					activeChar.sendSysMessage("You must target a clan member of the attacker!");
				}
				else if (!rawTarget.isPlayer())
				{
					activeChar.sendSysMessage("You must target a player with clan!");
				}
				else if ((target = rawTarget.asPlayer()).getClan() == null)
				{
					activeChar.sendSysMessage("Your target does not have any clan!");
				}
				else if (siege.checkIsAttacker(target.getClan()))
				{
					activeChar.sendSysMessage("Your target's clan is alredy participating!");
				}
				else
				{
					attacker = target.getClan();
				}
			}
			else
			{
				final Clan rawClan = ClanTable.getInstance().getClanByName(split[2]);
				if (rawClan == null)
				{
					activeChar.sendSysMessage("The given clan does not exist!");
				}
				else if (siege.checkIsAttacker(rawClan))
				{
					activeChar.sendSysMessage("The given clan is alredy participating!");
				}
				else
				{
					attacker = rawClan;
				}
			}
			
			if (attacker != null)
			{
				hall.addAttacker(attacker);
			}
		}
		else if (split[0].equals(COMMANDS[5]))
		{
			if (hall.isInSiege())
			{
				activeChar.sendSysMessage("The clan hall is in siege, cannot remove attackers now.");
				return false;
			}
			
			if (split.length < 3)
			{
				final WorldObject rawTarget = activeChar.getTarget();
				Player target = null;
				if (rawTarget == null)
				{
					activeChar.sendSysMessage("You must target a clan member of the attacker!");
				}
				else if (!rawTarget.isPlayer())
				{
					activeChar.sendSysMessage("You must target a player with clan!");
				}
				else if ((target = rawTarget.asPlayer()).getClan() == null)
				{
					activeChar.sendSysMessage("Your target does not have any clan!");
				}
				else if (!siege.checkIsAttacker(target.getClan()))
				{
					activeChar.sendSysMessage("Your target's clan is not participating!");
				}
				else
				{
					hall.removeAttacker(target.getClan());
				}
			}
			else
			{
				final Clan rawClan = ClanTable.getInstance().getClanByName(split[2]);
				if (rawClan == null)
				{
					activeChar.sendSysMessage("The given clan does not exist!");
				}
				else if (!siege.checkIsAttacker(rawClan))
				{
					activeChar.sendSysMessage("The given clan is not participating!");
				}
				else
				{
					hall.removeAttacker(rawClan);
				}
			}
		}
		else if (split[0].equals(COMMANDS[6]))
		{
			if (hall.isInSiege())
			{
				activeChar.sendSysMessage("The requested hall is in siege right now, cannot clear attacker list!");
			}
			else
			{
				siege.getAttackers().clear();
			}
		}
		else if (split[0].equals(COMMANDS[7]))
		{
			activeChar.sendPacket(new SiegeInfo(hall, activeChar));
		}
		else if (split[0].equals(COMMANDS[8]))
		{
			siege.cancelSiegeTask();
			switch (hall.getSiegeStatus())
			{
				case REGISTERING:
				{
					siege.prepareOwner();
					break;
				}
				case WAITING_BATTLE:
				{
					siege.startSiege();
					break;
				}
				case RUNNING:
				{
					siege.endSiege();
					break;
				}
			}
		}
		
		sendSiegableHallPage(activeChar, split[1], hall);
		return false;
	}
	
	/**
	 * Retrieves a {@code SiegableHall} based on its unique identifier.<br>
	 * It validates that the provided {@code id} is a valid integer.<br>
	 * If the hall cannot be found, it notifies the {@code gm}.
	 * @param id The string representation of the clan hall ID.
	 * @param gm The {@code Player} who is executing the command.
	 * @return The found {@code SiegableHall} object or {@code null} if not found.
	 */
	private SiegableHall getHall(String id, Player gm)
	{
		final int ch = parseInt(id);
		if (ch == 0)
		{
			gm.sendMessage("Wrong clan hall id, unparseable id!");
			return null;
		}
		
		final SiegableHall hall = CHSiegeManager.getInstance().getSiegableHall(ch);
		if (hall == null)
		{
			gm.sendMessage("Could not find the clan hall.");
		}
		
		return hall;
	}
	
	/**
	 * Converts a {@code String} into an integer.<br>
	 * Returns {@code 0} if the input is not a valid number.<br>
	 * Logs a warning message if a {@code NumberFormatException} occurs.
	 * @param st The string to be parsed.
	 * @return The resulting integer value.
	 */
	private int parseInt(String st)
	{
		int val = 0;
		try
		{
			val = Integer.parseInt(st);
		}
		catch (NumberFormatException e)
		{
			LOGGER.warning("Problem with AdminCHSiege: " + e.getMessage());
		}
		
		return val;
	}
	
	/**
	 * Sends a specific hall information page to the player.<br>
	 * This method constructs an {@code NpcHtmlMessage} using data from the provided {@code SiegableHall}.<br>
	 * It replaces placeholders with the correct hall name and owner details.
	 * @param activeChar The {@code Player} who will receive the message.
	 * @param hallId The unique identifier for the hall.
	 * @param hall The {@code SiegableHall} object containing the data to display.
	 */
	private void sendSiegableHallPage(Player activeChar, String hallId, SiegableHall hall)
	{
		final NpcHtmlMessage msg = new NpcHtmlMessage();
		msg.setFile(null, "data/html/admin/siegablehall.htm");
		msg.replace("%clanhallId%", hallId);
		msg.replace("%clanhallName%", hall.getName());
		if (hall.getOwnerId() > 0)
		{
			final Clan owner = ClanTable.getInstance().getClan(hall.getOwnerId());
			if (owner != null)
			{
				msg.replace("%clanhallOwner%", owner.getName());
			}
			else
			{
				msg.replace("%clanhallOwner%", "No Owner");
			}
		}
		else
		{
			msg.replace("%clanhallOwner%", "No Owner");
		}
		
		activeChar.sendPacket(msg);
	}
}
