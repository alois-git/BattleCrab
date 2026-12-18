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
package ai.bosses.Sailren;

import java.util.logging.Logger;

import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.enums.player.TeleportWhereType;
import org.l2jmobius.gameserver.entity.actor.instance.RaidBoss;
import org.l2jmobius.gameserver.entity.groups.Party;
import org.l2jmobius.gameserver.entity.zone.type.NoRestartZone;
import org.l2jmobius.gameserver.managers.GlobalVariablesManager;
import org.l2jmobius.gameserver.managers.ZoneManager;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;
import org.l2jmobius.gameserver.network.serverpackets.SpecialCamera;

/**
 * Handles the AI logic for the Sailren raid boss.<br>
 * This class manages party entry requirements, staged dinosaur spawns, and cinematic sequences.<br>
 * It also handles inactivity checks, instance timeouts, and respawn scheduling.
 * @author BazookaRpm
 */
public class Sailren extends Script
{
	// Logging.
	private static final Logger LOGGER = Logger.getLogger(Sailren.class.getName());
	
	// NPC identifiers.
	private static final int STATUE_NPC_ID = 32109; // Shilen's Stone Statue.
	private static final int MOVIE_NPC_ID = 32110; // Invisible NPC used for camera.
	private static final int SAILREN_NPC_ID = 29065;
	private static final int VELOCIRAPTOR_NPC_ID = 22218;
	private static final int PTEROSAUR_NPC_ID = 22199;
	private static final int TREX_NPC_ID = 22217;
	private static final int TELEPORT_CUBE_NPC_ID = 32107;
	
	// Item identifiers.
	private static final int GAZKH_ITEM_ID = 8784;
	
	// Skill holders.
	private static final SkillHolder CINEMATIC_ANIMATION_SKILL = new SkillHolder(5090, 1);
	
	// Zone configuration.
	private static final int SAILREN_ZONE_ID = 70049;
	private static final NoRestartZone SAILREN_ZONE = ZoneManager.getInstance().getZoneById(SAILREN_ZONE_ID, NoRestartZone.class);
	
	// Location constants.
	private static final Location LAIR_CENTER = new Location(27549, -6638, -2008);
	
	private static final Location VELOCIRAPTOR_BASE_LOCATION = new Location(27313, -6766, -1975);
	private static final int VELOCIRAPTOR_SPAWN_RANDOM = 150;
	
	private static final Location PTEROSAUR_SPAWN_LOCATION = new Location(27313, -6766, -1975);
	private static final Location TREX_SPAWN_LOCATION = new Location(27313, -6766, -1975);
	
	private static final Location TELEPORT_CUBE_SPAWN_LOCATION = new Location(27644, -6638, -2008);
	
	private static final int TELEPORT_STATUE_RADIUS = 1000;
	
	// Time and delay configuration.
	private static final long RESPAWN_DELAY_MILLIS = 3600000L; // 1 hour respawn, retail-like.
	private static final long MAX_FIGHT_DURATION_MILLIS = 3200L * 1000L; // ~53 minutes, retail-like.
	private static final long INACTIVITY_LIMIT_MILLIS = 600000L; // 10 minutes without attacks.
	private static final long INACTIVITY_CHECK_INTERVAL_MILLIS = 120000L; // 2 minutes.
	private static final long INITIAL_VELOCIRAPTOR_DELAY_MILLIS = 60000L; // 1 minute after entry.
	private static final long TREX_TO_SAILREN_DELAY_MILLIS = 180000L; // 3 minutes after T-Rex death.
	private static final long TELEPORT_CUBE_LIFETIME_MILLIS = 300000L; // 5 minutes.
	private static final long SAILREN_INTRO_INVUL_DELAY_MILLIS = 24600L;
	private static final long CAMERA_STEP_ONE_DELAY_MILLIS = 4100L;
	private static final long CAMERA_STEP_INTERVAL_MILLIS = 3000L;
	private static final long CAMERA_STEP_FIVE_TO_SIX_DELAY_MILLIS = 7000L;
	private static final long ANIMATION_INTERVAL_MILLIS = 2000L;
	private static final long MOVIE_NPC_LIFETIME_MILLIS = 26000L; // Respetar valor original.
	
	// Event identifiers.
	private static final String EVENT_ENTER = "ENTER";
	private static final String EVENT_EXIT = "EXIT";
	private static final String EVENT_SPAWN_VELOCIRAPTORS = "SPAWN_VELOCIRAPTORS";
	private static final String EVENT_SPAWN_SAILREN = "SPAWN_SAILREN";
	private static final String EVENT_ANIMATION = "ANIMATION";
	private static final String EVENT_CAMERA_STEP_ONE = "CAMERA_1";
	private static final String EVENT_CAMERA_STEP_TWO = "CAMERA_2";
	private static final String EVENT_CAMERA_STEP_THREE = "CAMERA_3";
	private static final String EVENT_CAMERA_STEP_FOUR = "CAMERA_4";
	private static final String EVENT_CAMERA_STEP_FIVE = "CAMERA_5";
	private static final String EVENT_CAMERA_STEP_SIX = "CAMERA_6";
	private static final String EVENT_ATTACK = "ATTACK";
	private static final String EVENT_CLEAR_STATUS = "CLEAR_STATUS";
	private static final String EVENT_TIMEOUT = "TIME_OUT";
	private static final String EVENT_CHECK_INACTIVITY = "CHECK_ATTACK";
	
	// Global variable key.
	private static final String GLOBAL_VAR_RESPAWN_TIME = "SailrenRespawn";
	
	// Status flags.
	private static final byte STATUS_ALIVE = 0;
	private static final byte STATUS_IN_FIGHT = 1;
	private static final byte STATUS_DEAD = 2;
	
	// Runtime state.
	private static byte _raidStatus = STATUS_ALIVE;
	private static int _killCount = 0;
	private static long _lastAttackTime = 0;
	
	/**
	 * Initializes the {@code Sailren} AI handler.<br>
	 * This constructor sets up required NPCs and IDs for the raid.<br>
	 * It also checks if the zone exists and determines the initial raid status.
	 */
	public Sailren()
	{
		// Zone must exist; otherwise, disable AI cleanly.
		if (SAILREN_ZONE == null)
		{
			LOGGER.warning(Sailren.class.getSimpleName() + ": Sailren zone " + SAILREN_ZONE_ID + " not found. AI disabled.");
			return;
		}
		
		addStartNpc(STATUE_NPC_ID, TELEPORT_CUBE_NPC_ID);
		addTalkId(STATUE_NPC_ID, TELEPORT_CUBE_NPC_ID);
		addFirstTalkId(STATUE_NPC_ID);
		addKillId(VELOCIRAPTOR_NPC_ID, PTEROSAUR_NPC_ID, TREX_NPC_ID, SAILREN_NPC_ID);
		addAttackId(VELOCIRAPTOR_NPC_ID, PTEROSAUR_NPC_ID, TREX_NPC_ID, SAILREN_NPC_ID);
		
		final long storedRespawnTime = GlobalVariablesManager.getInstance().getLong(GLOBAL_VAR_RESPAWN_TIME, 0);
		final long remainingDelay = storedRespawnTime - System.currentTimeMillis();
		if (remainingDelay > 0)
		{
			_raidStatus = STATUS_DEAD;
			startScriptTimer(EVENT_CLEAR_STATUS, remainingDelay);
		}
		else
		{
			_raidStatus = STATUS_ALIVE;
		}
	}
	
	/**
	 * Processes specific game events for the Sailren raid.<br>
	 * This method handles the dialogue bypasses, the raid entry and exit, and the timeout event.<br>
	 * It returns a string to indicate if the event was handled or should be passed to the superclass.
	 * @param event The name of the event being triggered.
	 * @param npc The {@code Npc} entity involved in the event.
	 * @param player The {@code Player} entity interacting with the raid.
	 * @return A {@code String} representing the result of the event processing.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case "32109-01.html":
			case "32109-01a.html":
			case "32109-02a.html":
			case "32109-03a.html":
			{
				return event;
			}
			case EVENT_ENTER:
			{
				return handleEnterEvent(npc, player);
			}
			case EVENT_EXIT:
			{
				if (player != null)
				{
					player.teleToLocation(TeleportWhereType.TOWN);
				}
				break;
			}
			case EVENT_TIMEOUT:
			{
				handleTimeout();
				break;
			}
		}
		return null;
	}
	
	/**
	 * Processes the timer events for the Sailren raid.<br>
	 * This method handles logic such as spawning enemies, cinematic camera movements, and timeout checks.
	 * @param event The name of the timer event being triggered.
	 * @param npc The {@code Npc} entity involved in the event.
	 * @param player The {@code Player} entity involved in the event.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case EVENT_SPAWN_VELOCIRAPTORS:
			{
				spawnVelociraptors();
				break;
			}
			case EVENT_SPAWN_SAILREN:
			{
				spawnSailrenWithCinematic();
				break;
			}
			case EVENT_ANIMATION:
			{
				if (npc != null)
				{
					npc.setTarget(npc);
					npc.doCast(CINEMATIC_ANIMATION_SKILL.getSkill());
					startScriptTimer(EVENT_ANIMATION, ANIMATION_INTERVAL_MILLIS, npc);
				}
				break;
			}
			case EVENT_CAMERA_STEP_ONE:
			{
				if (npc != null)
				{
					SAILREN_ZONE.broadcastPacket(new SpecialCamera(npc, 100, 180, 30, 3000, 1500, 20000, 0, 50, 1, 0, 0));
					startScriptTimer(EVENT_CAMERA_STEP_TWO, CAMERA_STEP_INTERVAL_MILLIS, npc);
				}
				break;
			}
			case EVENT_CAMERA_STEP_TWO:
			{
				if (npc != null)
				{
					SAILREN_ZONE.broadcastPacket(new SpecialCamera(npc, 150, 270, 25, 3000, 1500, 20000, 0, 30, 1, 0, 0));
					startScriptTimer(EVENT_CAMERA_STEP_THREE, CAMERA_STEP_INTERVAL_MILLIS, npc);
				}
				break;
			}
			case EVENT_CAMERA_STEP_THREE:
			{
				if (npc != null)
				{
					SAILREN_ZONE.broadcastPacket(new SpecialCamera(npc, 160, 360, 20, 3000, 1500, 20000, 10, 15, 1, 0, 0));
					startScriptTimer(EVENT_CAMERA_STEP_FOUR, CAMERA_STEP_INTERVAL_MILLIS, npc);
				}
				break;
			}
			case EVENT_CAMERA_STEP_FOUR:
			{
				if (npc != null)
				{
					SAILREN_ZONE.broadcastPacket(new SpecialCamera(npc, 160, 450, 10, 3000, 1500, 20000, 0, 10, 1, 0, 0));
					startScriptTimer(EVENT_CAMERA_STEP_FIVE, CAMERA_STEP_INTERVAL_MILLIS, npc);
				}
				break;
			}
			case EVENT_CAMERA_STEP_FIVE:
			{
				if (npc != null)
				{
					SAILREN_ZONE.broadcastPacket(new SpecialCamera(npc, 160, 560, 0, 3000, 1500, 20000, 0, 10, 1, 0, 0));
					startScriptTimer(EVENT_CAMERA_STEP_SIX, CAMERA_STEP_FIVE_TO_SIX_DELAY_MILLIS, npc);
				}
				break;
			}
			case EVENT_CAMERA_STEP_SIX:
			{
				if (npc != null)
				{
					SAILREN_ZONE.broadcastPacket(new SpecialCamera(npc, 70, 560, 0, 500, 1500, 7000, -15, 20, 1, 0, 0));
				}
				break;
			}
			case EVENT_ATTACK:
			{
				if ((npc != null) && npc.isRaid())
				{
					npc.setInvul(false);
					npc.setImmobilized(false);
				}
				break;
			}
			case EVENT_CLEAR_STATUS:
			{
				_raidStatus = STATUS_ALIVE;
				_killCount = 0;
				_lastAttackTime = 0;
				break;
			}
			case EVENT_TIMEOUT:
			{
				handleTimeout();
				break;
			}
			case EVENT_CHECK_INACTIVITY:
			{
				handleInactivityCheck();
				break;
			}
		}
	}
	
	/**
	 * Processes the logic for a player or party attempting to enter the raid.<br>
	 * It checks requirements like quest items and party leadership.<br>
	 * If successful, it teleports the party and starts the raid timers.
	 * @param npc The {@code Npc} instance representing the entry point.
	 * @param player The {@code Player} attempting to enter the raid.
	 * @return A {@code String} containing the HTML file name for the dialogue or result.
	 */
	private String handleEnterEvent(Npc npc, Player player)
	{
		String html = null;
		final Party party = (player != null) ? player.getParty() : null;
		
		if (party == null)
		{
			html = "32109-01.html";
		}
		else if (_raidStatus == STATUS_DEAD)
		{
			html = "32109-04.html";
		}
		else if (_raidStatus == STATUS_IN_FIGHT)
		{
			html = "32109-05.html";
		}
		else if (!party.isLeader(player))
		{
			html = "32109-03.html";
		}
		else if (!hasQuestItems(player, GAZKH_ITEM_ID))
		{
			html = "32109-02.html";
		}
		else
		{
			// Valid entry: consume Gazkh and move the party inside.
			takeItems(player, GAZKH_ITEM_ID, 1);
			_raidStatus = STATUS_IN_FIGHT;
			_killCount = 0;
			_lastAttackTime = System.currentTimeMillis();
			
			for (Player member : party.getMembers())
			{
				if ((member != null) && member.isInsideRadius3D(npc, TELEPORT_STATUE_RADIUS))
				{
					member.teleToLocation(LAIR_CENTER);
				}
			}
			
			startScriptTimer(EVENT_SPAWN_VELOCIRAPTORS, INITIAL_VELOCIRAPTOR_DELAY_MILLIS);
			startScriptTimer(EVENT_TIMEOUT, MAX_FIGHT_DURATION_MILLIS);
			startScriptTimer(EVENT_CHECK_INACTIVITY, INACTIVITY_CHECK_INTERVAL_MILLIS);
		}
		
		return html;
	}
	
	/**
	 * Spawns three {@code Velociraptor} NPCs at random locations.<br>
	 * It calculates positions based on the {@code VELOCIRAPTOR_BASE_LOCATION}.
	 */
	private void spawnVelociraptors()
	{
		for (int index = 0; index < 3; index++)
		{
			final int spawnX = VELOCIRAPTOR_BASE_LOCATION.getX() + getRandom(VELOCIRAPTOR_SPAWN_RANDOM);
			final int spawnY = VELOCIRAPTOR_BASE_LOCATION.getY() + getRandom(VELOCIRAPTOR_SPAWN_RANDOM);
			addSpawn(VELOCIRAPTOR_NPC_ID, spawnX, spawnY, VELOCIRAPTOR_BASE_LOCATION.getZ(), 0, false, 0);
		}
	}
	
	/**
	 * Spawns the Sailren raid boss and initiates the cinematic sequence.<br>
	 * This method creates both the boss and a special cinematic NPC.<br>
	 * It sets the boss to an invulnerable state before starting camera movements.<br>
	 * It also triggers several quest timers to coordinate animations and effects.
	 */
	private void spawnSailrenWithCinematic()
	{
		final Npc sailrenNpc = addSpawn(SAILREN_NPC_ID, LAIR_CENTER, false, 0);
		if (!(sailrenNpc instanceof RaidBoss))
		{
			LOGGER.warning(Sailren.class.getSimpleName() + ": Failed to spawn Sailren raid boss (ID: " + SAILREN_NPC_ID + ").");
			return;
		}
		
		final RaidBoss sailren = (RaidBoss) sailrenNpc;
		final Npc movieNpc = addSpawn(MOVIE_NPC_ID, sailren.getX(), sailren.getY(), sailren.getZ() + 30, 0, false, MOVIE_NPC_LIFETIME_MILLIS);
		if (movieNpc == null)
		{
			LOGGER.warning(Sailren.class.getSimpleName() + ": Failed to spawn Sailren cinematic NPC (ID: " + MOVIE_NPC_ID + ").");
			return;
		}
		
		sailren.setInvul(true);
		sailren.setImmobilized(true);
		
		// Initial camera shot.
		SAILREN_ZONE.broadcastPacket(new SpecialCamera(movieNpc, 60, 110, 30, 4000, 1500, 20000, 0, 65, 1, 0, 0));
		
		// Start cinematic sequence.
		startScriptTimer(EVENT_ATTACK, SAILREN_INTRO_INVUL_DELAY_MILLIS, sailren);
		startScriptTimer(EVENT_ANIMATION, ANIMATION_INTERVAL_MILLIS, movieNpc);
		startScriptTimer(EVENT_CAMERA_STEP_ONE, CAMERA_STEP_ONE_DELAY_MILLIS, movieNpc);
	}
	
	/**
	 * Handles the logic for when a raid instance times out.<br>
	 * It resets the {@code _raidStatus} to {@code STATUS_ALIVE}.<br>
	 * All players in the {@code SAILREN_ZONE} are teleported to town.<br>
	 * All NPCs in the zone are deleted.<br>
	 * The {@code _killCount} and {@code _lastAttackTime} are reset to {@code 0}.
	 */
	private void handleTimeout()
	{
		if (_raidStatus == STATUS_IN_FIGHT)
		{
			_raidStatus = STATUS_ALIVE;
		}
		
		if (SAILREN_ZONE != null)
		{
			for (Creature creature : SAILREN_ZONE.getCharactersInside())
			{
				if (creature == null)
				{
					continue;
				}
				
				if (creature.isPlayer())
				{
					creature.teleToLocation(TeleportWhereType.TOWN);
				}
				else if (creature.isNpc())
				{
					creature.deleteMe();
				}
			}
		}
		
		_killCount = 0;
		_lastAttackTime = 0;
	}
	
	/**
	 * Checks if the players have been inactive for too long.<br>
	 * This method runs only when the raid is in a fight status.<br>
	 * It cancels timers and notifies of a timeout if the inactivity limit is exceeded.<br>
	 * Otherwise, it restarts the inactivity check timer.
	 */
	private void handleInactivityCheck()
	{
		if (_raidStatus != STATUS_IN_FIGHT)
		{
			return;
		}
		
		if ((SAILREN_ZONE == null) || SAILREN_ZONE.getPlayersInside().isEmpty())
		{
			// No players inside: no reschedule.
			return;
		}
		
		if ((_lastAttackTime + INACTIVITY_LIMIT_MILLIS) < System.currentTimeMillis())
		{
			cancelScriptTimer(EVENT_TIMEOUT);
			cancelScriptTimer(EVENT_CHECK_INACTIVITY);
			notifyEvent(EVENT_TIMEOUT, null, null);
		}
		else
		{
			startScriptTimer(EVENT_CHECK_INACTIVITY, INACTIVITY_CHECK_INTERVAL_MILLIS);
		}
	}
	
	/**
	 * Handles the logic when an {@code Npc} is attacked.<br>
	 * Updates the last attack timestamp if the {@code Player} is in the correct zone.
	 * @param npc The {@code Npc} being attacked.
	 * @param attacker The {@code Player} performing the attack.
	 * @param damage The amount of damage dealt.
	 * @param isSummon Whether the attack was performed by a summon.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		if ((attacker != null) && (SAILREN_ZONE != null) && SAILREN_ZONE.isCharacterInZone(attacker))
		{
			_lastAttackTime = System.currentTimeMillis();
		}
	}
	
	/**
	 * Handles the logic when an {@code Npc} is killed by a {@code Player}.<br>
	 * This method updates raid progress and spawns new entities based on the specific NPC ID.<br>
	 * It manages kill counts, respawn timers, and quest status transitions.
	 * @param npc The {@code Npc} that was defeated.
	 * @param killer The {@code Player} who dealt the killing blow.
	 * @param isSummon Indicates if the kill was performed by a summon.
	 */
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		if ((killer == null) || (SAILREN_ZONE == null) || !SAILREN_ZONE.isCharacterInZone(killer))
		{
			return;
		}
		
		switch (npc.getId())
		{
			case SAILREN_NPC_ID:
			{
				_raidStatus = STATUS_DEAD;
				
				addSpawn(TELEPORT_CUBE_NPC_ID, TELEPORT_CUBE_SPAWN_LOCATION, false, TELEPORT_CUBE_LIFETIME_MILLIS);
				
				final long respawnTime = System.currentTimeMillis() + RESPAWN_DELAY_MILLIS;
				GlobalVariablesManager.getInstance().set(GLOBAL_VAR_RESPAWN_TIME, respawnTime);
				
				cancelScriptTimer(EVENT_CHECK_INACTIVITY);
				cancelScriptTimer(EVENT_TIMEOUT);
				
				startScriptTimer(EVENT_CLEAR_STATUS, RESPAWN_DELAY_MILLIS);
				startScriptTimer(EVENT_TIMEOUT, TELEPORT_CUBE_LIFETIME_MILLIS);
				break;
			}
			case VELOCIRAPTOR_NPC_ID:
			{
				_killCount++;
				if (_killCount == 3)
				{
					final Npc pterosaur = addSpawn(PTEROSAUR_NPC_ID, PTEROSAUR_SPAWN_LOCATION, false, 0);
					if (pterosaur != null)
					{
						addAttackDesire(pterosaur, killer);
					}
					_killCount = 0;
				}
				break;
			}
			case PTEROSAUR_NPC_ID:
			{
				final Npc trex = addSpawn(TREX_NPC_ID, TREX_SPAWN_LOCATION, false, 0);
				if (trex != null)
				{
					addAttackDesire(trex, killer);
				}
				break;
			}
			case TREX_NPC_ID:
			{
				startScriptTimer(EVENT_SPAWN_SAILREN, TREX_TO_SAILREN_DELAY_MILLIS);
				break;
			}
		}
	}
	
	/**
	 * Unloads the {@code Sailren} script.<br>
	 * If the boss is currently in a fight, it forces an instance cleanup by triggering a timeout event.
	 * @param removeFromList Determines whether to remove this script from the active list.
	 */
	@Override
	public void unload(boolean removeFromList)
	{
		if (_raidStatus == STATUS_IN_FIGHT)
		{
			LOGGER.info(Sailren.class.getSimpleName() + ": Unloading script while Sailren is active. Forcing instance cleanup.");
			notifyEvent(EVENT_TIMEOUT, null, null);
		}
		
		super.unload(removeFromList);
	}
	
	/**
	 * Determines the dialogue file to display when a {@code Player} talks to an {@code Npc} for the first time.<br>
	 * It returns a string containing the unique ID of the {@code Npc} followed by the .html extension.
	 * @param npc The {@code Npc} entity being interacted with.
	 * @param player The {@code Player} initiating the conversation.
	 * @return A string representing the path to the dialogue file.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		return npc.getId() + ".html";
	}
	
	/**
	 * This is the entry point for the {@code Sailren} class.<br>
	 * It initializes a new instance of the raid boss handler.
	 * @param args The command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new Sailren();
	}
}
