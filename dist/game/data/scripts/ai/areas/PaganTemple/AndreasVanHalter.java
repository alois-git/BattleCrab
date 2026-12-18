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
package ai.areas.PaganTemple;

import java.util.List;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.atomic.AtomicInteger;

import org.l2jmobius.gameserver.data.xml.DoorData;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.instance.Door;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;
import org.l2jmobius.gameserver.network.serverpackets.PlaySound;
import org.l2jmobius.gameserver.network.serverpackets.ServerPacket;
import org.l2jmobius.gameserver.network.serverpackets.SocialAction;
import org.l2jmobius.gameserver.network.serverpackets.SpecialCamera;

/**
 * This class handles the raid AI for the {@code AndreasVanHalter} boss.<br>
 * It manages a sequence including balcony cleanup, door swapping, a ritual cinematic, and final boss combat.
 * @author Altur
 */
public class AndreasVanHalter extends Script
{
	// NPCs
	private static final int BOSS = 29062;
	private static final int RITUAL_OFFERING = 32038;
	private static final int ALTAR_GATEKEEPER = 32051;
	private static final int CAMERA_DUMMY = 13014;
	private static final int CAPTAIN_ROYAL_GUARD_A = 22175;
	private static final int CAPTAIN_ROYAL_GUARD_B = 22188;
	private static final int ROYAL_GUARD_BALCONY = 22176;
	private static final int ROYAL_GUARD_AID = 22189;
	
	private static final int[] BALCONY_MOBS =
	{
		CAPTAIN_ROYAL_GUARD_A,
		CAPTAIN_ROYAL_GUARD_B,
		ROYAL_GUARD_BALCONY,
		ROYAL_GUARD_AID
	};
	
	// Doors (retail HighFive Pagan Temple altar 3rd floor).
	private static final int BALCONY_DOOR_1 = 19160014;
	private static final int BALCONY_DOOR_2 = 19160015;
	private static final int ALTAR_DOOR_1 = 19160016;
	private static final int ALTAR_DOOR_2 = 19160017;
	
	// Locations (retail PTS confirmed).
	private static final Location RITUAL_VICTIM_SPAWN = new Location(-16384, -53197, -10439, 15992);
	private static final Location CAMERA_SPAWN = new Location(-16362, -53754, -10439);
	private static final Location BOSS_FALLBACK = new Location(-16393, -53433, -10439);
	private static final Location BALCONY_DOOR_1_FALLBACK = new Location(-15690, -54030, -10439);
	private static final Location BALCONY_DOOR_2_FALLBACK = new Location(-17150, -54064, -10439);
	private static final Location[] ALTAR_GATEKEEPER_SPAWNS =
	{
		new Location(-17248, -54832, -10424, 16384),
		new Location(-15547, -54835, -10424, 16384),
		new Location(-18116, -54831, -10579, 16384),
		new Location(-14645, -54836, -10577, 16384)
	};
	
	// Skill (retail PTS Curse Poison lvl 7 cast on the ritual offering NPC).
	private static final SkillHolder RITUAL_SKILL = new SkillHolder(1168, 7);
	
	// 16 kills triggers the ritual without waiting for respawns (~80% of the 20 mobs reachable near the altar).
	private static final int BALCONY_KILLS_THRESHOLD = 16;
	private static final long RAID_RESET_DELAY = 5 * 60 * 60 * 1000L;
	// Z below altar floor (-10439) means the boss was dragged toward the balcony floor (-10594).
	private static final int ANTI_GLITCH_Z = -10500;
	private static final int ANTI_GLITCH_DOOR_RANGE = 200;
	
	// State
	private static final int STATUS_DORMANT = 0;
	private static final int STATUS_CINEMATIC = 1;
	private static final int STATUS_FIGHT = 2;
	
	private int _status = STATUS_DORMANT;
	private final AtomicInteger _balconyKills = new AtomicInteger(0);
	private long _lastAttack;
	private Npc _boss;
	private Npc _camera;
	private Npc _ritualVictim;
	private final List<Npc> _spawned = new CopyOnWriteArrayList<>();
	
	/**
	 * Private constructor for the {@code AndreasVanHalter} class.<br>
	 * This constructor initializes the required spawn, attack, and kill IDs.<br>
	 * It ensures that the script correctly handles the boss and balcony mobs.
	 */
	private AndreasVanHalter()
	{
		addSpawnId(BOSS);
		addAttackId(BOSS);
		addKillId(BOSS);
		addKillId(BALCONY_MOBS);
	}
	
	/**
	 * Handles specific script events for the Andreas Van Halter raid.<br>
	 * This method manages cinematic sequences and raid state transitions.
	 * @param event The name of the event to trigger.
	 * @param npc The {@code Npc} instance associated with the event.
	 * @param player The {@code Player} instance involved in the action.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if (event == null)
		{
			return;
		}
		switch (event)
		{
			case "CINEMATIC_1":
			{
				if ((_boss == null) || _boss.isDead() || (_ritualVictim == null))
				{
					return;
				}
				
				_boss.setHeading(16384);
				_camera = addSpawn(CAMERA_DUMMY, CAMERA_SPAWN, false, 30_000);
				
				if (_camera != null)
				{
					_spawned.add(_camera);
				}
				
				_boss.setTarget(_ritualVictim);
				_boss.doCast(RITUAL_SKILL.getSkill());
				_boss.setImmobilized(true);
				broadcastCinematic(new PlaySound(0, "BS04_A", 1, _boss.getObjectId(), _boss.getX(), _boss.getY(), _boss.getZ()));
				
				if (_camera != null)
				{
					broadcastCinematic(new SpecialCamera(_camera, 1500, 88, 89, 0, 5000, 0, 0, 1, 0, 0));
				}
				
				startScriptTimer("CINEMATIC_2", 300, _boss);
				break;
			}
			case "CINEMATIC_2":
			{
				if ((_ritualVictim != null) && !_ritualVictim.isDead())
				{
					_ritualVictim.broadcastPacket(new SocialAction(_ritualVictim.getObjectId(), 1));
					_ritualVictim.setCurrentHp(0);
				}
				
				if (_camera != null)
				{
					broadcastCinematic(new SpecialCamera(_camera, 1500, 88, 89, 0, 5000, 0, 0, 1, 0, 0));
				}
				
				startScriptTimer("CINEMATIC_3", 300, _boss);
				break;
			}
			case "CINEMATIC_3":
			{
				if ((_ritualVictim != null) && !_ritualVictim.isDead())
				{
					_ritualVictim.deleteMe();
				}
				_ritualVictim = null;
				
				if (_camera != null)
				{
					broadcastCinematic(new SpecialCamera(_camera, 450, 88, 3, 5500, 5000, 0, 0, 1, 0, 0));
				}
				
				startScriptTimer("CINEMATIC_4", 9400, _boss);
				break;
			}
			case "CINEMATIC_4":
			{
				if (_camera != null)
				{
					broadcastCinematic(new SpecialCamera(_camera, 500, 88, 4, 5000, 5000, 0, 0, 1, 0, 0));
				}
				
				startScriptTimer("CINEMATIC_5", 5000, _boss);
				break;
			}
			case "CINEMATIC_5":
			{
				if (_camera != null)
				{
					broadcastCinematic(new SpecialCamera(_camera, 3000, 88, 4, 6000, 5000, 0, 0, 1, 0, 0));
				}
				
				startScriptTimer("CINEMATIC_END", 6000, _boss);
				break;
			}
			case "CINEMATIC_END":
			{
				// Acolyte minions (29063/29064) are spawned automatically from the boss <minions> stats.
				if (_boss != null)
				{
					_boss.setImmobilized(false);
				}
				
				if (_camera != null)
				{
					_camera.deleteMe();
					_camera = null;
				}
				
				_status = STATUS_FIGHT;
				break;
			}
			case "RESET_CHECK":
			{
				if ((_boss != null) && !_boss.isDead() && !_boss.isAttackingNow() && ((System.currentTimeMillis() - _lastAttack) >= RAID_RESET_DELAY))
				{
					resetRaid();
				}
				break;
			}
		}
	}
	
	/**
	 * This method is called when an {@code Npc} spawns.<br>
	 * It initializes the boss state if the {@code Npc} ID matches the {@code BOSS} constant.<br>
	 * It also updates door states and starts a quest timer.
	 * @param npc The {@code Npc} instance that has just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		if (npc.getId() != BOSS)
		{
			return;
		}
		_boss = npc;
		_status = STATUS_DORMANT;
		_balconyKills.set(0);
		_lastAttack = System.currentTimeMillis();
		
		openDoor(BALCONY_DOOR_1);
		openDoor(BALCONY_DOOR_2);
		closeDoor(ALTAR_DOOR_1);
		closeDoor(ALTAR_DOOR_2);
		
		startScriptTimer("RESET_CHECK", 60_000, npc, true);
	}
	
	/**
	 * Handles logic when an {@code Npc} is attacked by a {@code Player}.<br>
	 * This method updates the last attack time and prevents the boss from getting stuck.<br>
	 * It teleports the boss to fallback locations if it is too close to specific doors.
	 * @param npc The {@code Npc} being attacked.
	 * @param attacker The {@code Player} performing the attack.
	 * @param damage The amount of damage dealt.
	 * @param isSummon Whether the attack was performed by a summon.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		if ((npc.getId() != BOSS) || (attacker == null))
		{
			return;
		}
		_lastAttack = System.currentTimeMillis();
		
		if (npc.getZ() <= ANTI_GLITCH_Z)
		{
			npc.teleToLocation(BOSS_FALLBACK, false);
			return;
		}
		
		final Door altar1 = DoorData.getInstance().getDoor(ALTAR_DOOR_1);
		if ((altar1 != null) && (npc.calculateDistance2D(altar1) <= ANTI_GLITCH_DOOR_RANGE))
		{
			npc.teleToLocation(BALCONY_DOOR_1_FALLBACK, false);
			return;
		}
		
		final Door altar2 = DoorData.getInstance().getDoor(ALTAR_DOOR_2);
		if ((altar2 != null) && (npc.calculateDistance2D(altar2) <= ANTI_GLITCH_DOOR_RANGE))
		{
			npc.teleToLocation(BALCONY_DOOR_2_FALLBACK, false);
		}
	}
	
	/**
	 * This method is called when an {@code Npc} is killed.<br>
	 * It checks if the killed entity is the boss to clean up the raid.<br>
	 * It also tracks balcony kills to trigger the ritual once a threshold is met.
	 * @param npc The {@code Npc} that was killed.
	 * @param killer The {@code Player} who performed the kill.
	 * @param isSummon Indicates if the kill was performed by a summon.
	 */
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		if (npc.getId() == BOSS)
		{
			cleanupRaid();
			return;
		}
		
		if (_status != STATUS_DORMANT)
		{
			return;
		}
		
		// Atomic to survive AOE wipes that kill several balcony mobs in the same tick.
		if (_balconyKills.incrementAndGet() == BALCONY_KILLS_THRESHOLD)
		{
			triggerRitual();
		}
	}
	
	/**
	 * Starts the ritual cinematic sequence.<br>
	 * This method updates the status to {@code STATUS_CINEMATIC}.<br>
	 * It manages door states and spawns required NPCs for the scene.
	 */
	private void triggerRitual()
	{
		if ((_boss == null) || _boss.isDead())
		{
			return;
		}
		_status = STATUS_CINEMATIC;
		
		closeDoor(BALCONY_DOOR_1);
		closeDoor(BALCONY_DOOR_2);
		openDoor(ALTAR_DOOR_1);
		openDoor(ALTAR_DOOR_2);
		
		for (Location loc : ALTAR_GATEKEEPER_SPAWNS)
		{
			final Npc gatekeeper = addSpawn(ALTAR_GATEKEEPER, loc, false, 0);
			if (gatekeeper != null)
			{
				_spawned.add(gatekeeper);
			}
		}
		
		_ritualVictim = addSpawn(RITUAL_OFFERING, RITUAL_VICTIM_SPAWN, false, 0);
		if (_ritualVictim != null)
		{
			_spawned.add(_ritualVictim);
		}
		
		startScriptTimer("CINEMATIC_1", 3000, _boss);
	}
	
	/**
	 * Resets the raid state to its initial configuration.<br>
	 * Sets the status to {@code STATUS_DORMANT}.<br>
	 * Clears the balcony kill count and updates the last attack time.<br>
	 * Removes ephemeral entities and resets door positions.
	 */
	private void resetRaid()
	{
		_status = STATUS_DORMANT;
		_balconyKills.set(0);
		_lastAttack = System.currentTimeMillis();
		
		// After a failed raid the boss returns to its spot.
		if ((_boss != null) && (_boss.getSpawn() != null))
		{
			_boss.teleToLocation(_boss.getSpawn().getLocation(), false);
		}
		
		despawnEphemeral();
		openDoor(BALCONY_DOOR_1);
		openDoor(BALCONY_DOOR_2);
		closeDoor(ALTAR_DOOR_1);
		closeDoor(ALTAR_DOOR_2);
	}
	
	/**
	 * Resets the raid state to its initial dormant configuration.<br>
	 * This method clears kill counts and resets door positions.<br>
	 * It also removes ephemeral entities and cancels active timers.
	 */
	private void cleanupRaid()
	{
		_status = STATUS_DORMANT;
		_balconyKills.set(0);
		despawnEphemeral();
		openDoor(BALCONY_DOOR_1);
		openDoor(BALCONY_DOOR_2);
		closeDoor(ALTAR_DOOR_1);
		closeDoor(ALTAR_DOOR_2);
		cancelScriptTimer("RESET_CHECK", _boss);
		_boss = null;
	}
	
	/**
	 * Removes all temporarily spawned NPCs from the world.<br>
	 * Clears the internal list of spawned entities.<br>
	 * Resets the camera and ritual victim references to {@code null}.
	 */
	private void despawnEphemeral()
	{
		for (Npc npc : _spawned)
		{
			if ((npc != null) && !npc.isDead())
			{
				npc.deleteMe();
			}
		}
		_spawned.clear();
		_camera = null;
		_ritualVictim = null;
	}
	
	/**
	 * Sends a specific packet to all players near the boss.<br>
	 * This method ensures that only active cinematic events are broadcasted.<br>
	 * It checks if the {@code _boss} instance is not {@code null} before sending.
	 * @param packet The {@code ServerPacket} to be sent to the clients.
	 */
	private void broadcastCinematic(ServerPacket packet)
	{
		if (_boss == null)
		{
			return;
		}
		
		_boss.broadcastPacket(packet);
	}
	
	/**
	 * Opens a specific door based on its unique identifier.<br>
	 * This method checks if the {@code Door} exists and is currently closed.<br>
	 * If both conditions are met, it triggers the open action.
	 * @param doorId The unique ID of the door to be opened.
	 */
	private static void openDoor(int doorId)
	{
		final Door door = DoorData.getInstance().getDoor(doorId);
		if ((door != null) && !door.isOpen())
		{
			door.openMe();
		}
	}
	
	/**
	 * Closes a specific door based on its unique identifier.<br>
	 * This method checks if the door exists and is currently open before closing it.
	 * @param doorId The unique ID of the door to be closed.
	 */
	private static void closeDoor(int doorId)
	{
		final Door door = DoorData.getInstance().getDoor(doorId);
		if ((door != null) && door.isOpen())
		{
			door.closeMe();
		}
	}
	
	/**
	 * This is the entry point for the {@code AndreasVanHalter} script.<br>
	 * It initializes a new instance of the class to start the raid logic.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new AndreasVanHalter();
	}
}
