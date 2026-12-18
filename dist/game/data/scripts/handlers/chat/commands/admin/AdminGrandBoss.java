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

import java.time.Instant;
import java.time.ZoneId;
import java.time.format.DateTimeFormatter;
import java.util.Arrays;
import java.util.StringTokenizer;

import org.l2jmobius.gameserver.cache.HtmCache;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.zone.type.NoRestartZone;
import org.l2jmobius.gameserver.handler.IAdminCommandHandler;
import org.l2jmobius.gameserver.managers.GrandBossManager;
import org.l2jmobius.gameserver.managers.ScriptManager;
import org.l2jmobius.gameserver.managers.ZoneManager;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;
import org.l2jmobius.gameserver.util.StatSet;

import ai.bosses.Antharas.Antharas;
import ai.bosses.Baium.Baium;

/**
 * Handles the admin command for spawning or managing Grand Bosses.<br>
 * This class allows administrators to interact with {@code GrandBossManager} to manipulate boss entities in the game world.
 * @author St3eT, Skache, Mobius
 */
public class AdminGrandBoss implements IAdminCommandHandler
{
	private static final DateTimeFormatter RESPAWN_FORMAT = DateTimeFormatter.ofPattern("yyyy-MM-dd HH:mm:ss");
	
	private static final int ANTHARAS = 29019; // Antharas
	private static final NoRestartZone ANTHARAS_ZONE = ZoneManager.getInstance().getZoneById(70050, NoRestartZone.class); // Antharas Nest
	private static final int VALAKAS = 29028; // Valakas
	private static final NoRestartZone VALAKAS_ZONE = ZoneManager.getInstance().getZoneById(70052, NoRestartZone.class); // Valakas Nest
	private static final int BAIUM = 29020; // Baium
	private static final NoRestartZone BAIUM_ZONE = ZoneManager.getInstance().getZoneById(70051, NoRestartZone.class); // Baium Nest
	private static final int QUEENANT = 29001; // Queen Ant
	private static final int ORFEN = 29014; // Orfen
	private static final int CORE = 29006; // Core
	private static final int ZAKEN = 29022; // Zaken
	private static final NoRestartZone ZAKEN_ZONE = ZoneManager.getInstance().getZoneById(70053, NoRestartZone.class); // Zaken Ship
	private static final int FRINTEZZA = 29045; // Frintezza
	private static final NoRestartZone FRINTEZZA_ZONE = ZoneManager.getInstance().getZoneById(70054, NoRestartZone.class); // Frintezza Hall
	
	private static final String[] ADMIN_COMMANDS =
	{
		"admin_grandboss",
		"admin_grandboss_skip",
		"admin_grandboss_respawn",
		"admin_grandboss_minions",
		"admin_grandboss_abort",
	};
	
	/**
	 * Processes administrative commands for managing grand bosses.<br>
	 * It handles actions like skipping waits, respawning, and aborting fights.
	 * @param command The raw command string entered by the player.
	 * @param activeChar The {@code Player} who executed the command.
	 * @return Always returns {@code true}.
	 */
	@Override
	public boolean onCommand(String command, Player activeChar)
	{
		final StringTokenizer st = new StringTokenizer(command, " ");
		final String actualCommand = st.nextToken();
		switch (actualCommand.toLowerCase())
		{
			case "admin_grandboss":
			{
				if (st.hasMoreTokens())
				{
					final int grandBossId = Integer.parseInt(st.nextToken());
					manageHtml(activeChar, grandBossId);
				}
				else
				{
					final NpcHtmlMessage html = new NpcHtmlMessage(0, 1);
					html.setHtml(HtmCache.getInstance().getHtm(activeChar, "data/html/admin/grandboss/grandboss.htm"));
					activeChar.sendPacket(html);
				}
				break;
			}
			
			case "admin_grandboss_skip":
			{
				if (st.hasMoreTokens())
				{
					final int grandBossId = Integer.parseInt(st.nextToken());
					if (grandBossId == ANTHARAS)
					{
						antharasAi().notifyEvent("SKIP_WAITING", null, activeChar);
						manageHtml(activeChar, grandBossId);
					}
					else
					{
						activeChar.sendSysMessage("Wrong ID!");
					}
				}
				else
				{
					activeChar.sendSysMessage("Usage: //grandboss_skip Id");
				}
				break;
			}
			case "admin_grandboss_respawn":
			{
				if (st.hasMoreTokens())
				{
					final int grandBossId = Integer.parseInt(st.nextToken());
					
					switch (grandBossId)
					{
						case ANTHARAS:
						{
							antharasAi().notifyEvent("RESPAWN_ANTHARAS", null, activeChar);
							manageHtml(activeChar, grandBossId);
							break;
						}
						case BAIUM:
						{
							baiumAi().notifyEvent("RESPAWN_BAIUM", null, activeChar);
							manageHtml(activeChar, grandBossId);
							break;
						}
						default:
						{
							activeChar.sendSysMessage("Wrong ID!");
							break;
						}
					}
				}
				else
				{
					activeChar.sendSysMessage("Usage: //grandboss_respawn Id");
				}
				break;
			}
			case "admin_grandboss_minions":
			{
				if (st.hasMoreTokens())
				{
					final int grandBossId = Integer.parseInt(st.nextToken());
					
					switch (grandBossId)
					{
						case ANTHARAS:
						{
							antharasAi().notifyEvent("DESPAWN_MINIONS", null, activeChar);
							break;
						}
						case BAIUM:
						{
							baiumAi().notifyEvent("DESPAWN_MINIONS", null, activeChar);
							break;
						}
						default:
						{
							activeChar.sendSysMessage("Wrong ID!");
							break;
						}
					}
				}
				else
				{
					activeChar.sendSysMessage("Usage: //grandboss_minions Id");
				}
				break;
			}
			case "admin_grandboss_abort":
			{
				if (st.hasMoreTokens())
				{
					final int grandBossId = Integer.parseInt(st.nextToken());
					
					switch (grandBossId)
					{
						case ANTHARAS:
						{
							antharasAi().notifyEvent("ABORT_FIGHT", null, activeChar);
							manageHtml(activeChar, grandBossId);
							break;
						}
						case BAIUM:
						{
							baiumAi().notifyEvent("ABORT_FIGHT", null, activeChar);
							manageHtml(activeChar, grandBossId);
							break;
						}
						default:
						{
							activeChar.sendSysMessage("Wrong ID!");
							break;
						}
					}
				}
				else
				{
					activeChar.sendSysMessage("Usage: //grandboss_abort Id");
				}
				break;
			}
		}
		
		return true;
	}
	
	/**
	 * This method handles the display of information for a specific grand boss.<br>
	 * It retrieves the boss status, respawn time, and zone player count.<br>
	 * The gathered data is then sent to the {@code Player} as an HTML message.<br>
	 * If the provided ID is invalid, it sends a system message to the user.
	 * @param activeChar The {@code Player} who will receive the information packet.
	 * @param grandBossId The unique identifier for the boss being queried.
	 */
	private void manageHtml(Player activeChar, int grandBossId)
	{
		if (Arrays.asList(ANTHARAS, VALAKAS, BAIUM, QUEENANT, ORFEN, CORE, ZAKEN, FRINTEZZA).contains(grandBossId))
		{
			final int bossStatus = GrandBossManager.getInstance().getStatus(grandBossId);
			NoRestartZone bossZone = null;
			String textColor = null;
			String text = null;
			String htmlPatch = null;
			int deadStatus = 0;
			
			switch (grandBossId)
			{
				case ANTHARAS:
				{
					bossZone = ANTHARAS_ZONE;
					htmlPatch = "data/html/admin/grandboss/grandboss_antharas.htm";
					break;
				}
				case VALAKAS:
				{
					bossZone = VALAKAS_ZONE;
					htmlPatch = "data/html/admin/grandboss/grandboss_valakas.htm";
					break;
				}
				case BAIUM:
				{
					bossZone = BAIUM_ZONE;
					htmlPatch = "data/html/admin/grandboss/grandboss_baium.htm";
					break;
				}
				case QUEENANT:
				{
					htmlPatch = "data/html/admin/grandboss/grandboss_queenant.htm";
					break;
				}
				case ORFEN:
				{
					htmlPatch = "data/html/admin/grandboss/grandboss_orfen.htm";
					break;
				}
				case CORE:
				{
					htmlPatch = "data/html/admin/grandboss/grandboss_core.htm";
					break;
				}
				case ZAKEN:
				{
					bossZone = ZAKEN_ZONE;
					htmlPatch = "data/html/admin/grandboss/grandboss_zaken.htm";
					break;
				}
				case FRINTEZZA:
				{
					bossZone = FRINTEZZA_ZONE;
					htmlPatch = "data/html/admin/grandboss/grandboss_frintezza.htm";
					break;
				}
			}
			
			if (Arrays.asList(ANTHARAS, VALAKAS, BAIUM, FRINTEZZA).contains(grandBossId))
			{
				deadStatus = 3;
				switch (bossStatus)
				{
					case 0:
					{
						textColor = "00FF00"; // Green.
						text = "Alive";
						break;
					}
					case 1:
					{
						textColor = "FFFF00"; // Yellow.
						text = "Waiting";
						break;
					}
					case 2:
					{
						textColor = "FF9900"; // Orange.
						text = "In Fight";
						break;
					}
					case 3:
					{
						textColor = "FF0000"; // Red.
						text = "Dead";
						break;
					}
				}
			}
			else
			{
				deadStatus = 1;
				switch (bossStatus)
				{
					case 0:
					{
						textColor = "00FF00"; // Green.
						text = "Alive";
						break;
					}
					case 1:
					{
						textColor = "FF0000"; // Red.
						text = "Dead";
						break;
					}
				}
			}
			
			final StatSet info = GrandBossManager.getInstance().getStatSet(grandBossId);
			final String bossRespawn = RESPAWN_FORMAT.format(Instant.ofEpochMilli(info.getLong("respawn_time")).atZone(ZoneId.systemDefault()));
			final NpcHtmlMessage html = new NpcHtmlMessage(0, 1);
			html.setHtml(HtmCache.getInstance().getHtm(activeChar, htmlPatch));
			html.replace("%bossStatus%", text);
			html.replace("%bossColor%", textColor);
			html.replace("%respawnTime%", bossStatus == deadStatus ? bossRespawn : "Already respawned!");
			html.replace("%playersInside%", bossZone != null ? String.valueOf(bossZone.getPlayersInside().size()) : "Zone not found!");
			activeChar.sendPacket(html);
		}
		else
		{
			activeChar.sendSysMessage("Wrong ID!");
		}
	}
	
	/**
	 * Retrieves the AI script for the Antharas boss.<br>
	 * It fetches the {@code Quest} object from the {@code ScriptManager}.
	 * @return The {@code Quest} object associated with the Antharas AI.
	 */
	private Quest antharasAi()
	{
		return ScriptManager.getInstance().getScript(Antharas.class.getSimpleName());
	}
	
	/**
	 * Retrieves the quest script for the {@code Baium} boss.<br>
	 * This method fetches the script from the {@code ScriptManager}.
	 * @return The {@code Quest} object associated with {@code Baium}.
	 */
	private Quest baiumAi()
	{
		return ScriptManager.getInstance().getScript(Baium.class.getSimpleName());
	}
	
	/**
	 * Retrieves the list of available admin commands.<br>
	 * This method returns all registered command strings for this handler.
	 * @return An array of {@code String} containing the command names.
	 */
	@Override
	public String[] getCommandList()
	{
		return ADMIN_COMMANDS;
	}
}
