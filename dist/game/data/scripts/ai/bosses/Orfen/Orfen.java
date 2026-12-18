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
package ai.bosses.Orfen;

import java.util.Collection;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;
import java.util.logging.Logger;

import org.l2jmobius.commons.time.TimeUtil;
import org.l2jmobius.gameserver.config.GrandBossConfig;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Attackable;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.instance.GrandBoss;
import org.l2jmobius.gameserver.entity.spawns.Spawn;
import org.l2jmobius.gameserver.entity.zone.type.BossZone;
import org.l2jmobius.gameserver.managers.GrandBossManager;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.network.serverpackets.NpcSay;
import org.l2jmobius.gameserver.network.serverpackets.PlaySound;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the AI logic for the {@code Orfen} grand boss.<br>
 * It manages spawn cycles, minion behavior, and teleport mechanics based on health thresholds.
 * @author BazookaRpm
 */
public class Orfen extends Script
{
	// Logging.
	private static final Logger LOGGER = Logger.getLogger(Orfen.class.getName());
	
	// NPC identifiers.
	private static final int ORFEN_NPC_ID = 29014;
	// private static final int RAIKEL_NPC_ID = 29015;
	private static final int RAIKEL_LEOS_NPC_ID = 29016;
	// private static final int RIBA_NPC_ID = 29017;
	private static final int RIBA_IREN_NPC_ID = 29018;
	
	// Boss status flags.
	private static final byte STATUS_ALIVE = 0;
	private static final byte STATUS_DEAD = 1;
	
	// Event identifiers.
	private static final String EVENT_ORFEN_UNLOCK = "orfen_unlock";
	private static final String EVENT_CHECK_ORFEN_POSITION = "check_orfen_pos";
	private static final String EVENT_CHECK_MINION_LOCATION = "check_minion_loc";
	private static final String EVENT_DESPAWN_MINIONS = "despawn_minions";
	private static final String EVENT_SPAWN_MINION = "spawn_minion";
	
	// Timing configuration.
	private static final long MILLIS_PER_HOUR = 3600000L;
	private static final int CHECK_POSITION_INTERVAL_MS = 10000;
	private static final int CHECK_MINION_INTERVAL_MS = 10000;
	private static final int MINION_DESPAWN_DELAY_MS = 20000;
	private static final int MINION_RESPAWN_DELAY_MS = 360000;
	
	// Distance thresholds.
	private static final int MINION_FOLLOW_RADIUS = 3000;
	private static final int TELEPORT_SKILL_MAX_RANGE = 1000;
	private static final int TELEPORT_SKILL_MIN_RANGE = 300;
	
	// HP thresholds (fractions).
	private static final double ORFEN_TELEPORT_HP_FRACTION = 0.5;
	private static final double ORFEN_RETURN_HP_FRACTION = 0.95;
	private static final double RIBA_IREN_HEAL_HP_FRACTION = 0.5;
	
	// Probabilities (1 / N).
	private static final int SKILL_SEE_REACTION_CHANCE = 5; // 1 / 5.
	private static final int ORFEN_ATTACK_TELEPORT_CHANCE = 10; // 1 / 10.
	private static final int RAIKEL_FACTION_SKILL_CHANCE = 20; // 1 / 20.
	private static final int RIBA_IREN_BASE_HEAL_CHANCE = 10; // getRandom(10) < chance.
	private static final int RIBA_IREN_ORFEN_HEAL_CHANCE = 9;
	
	// Skill holders.
	private static final SkillHolder PARALYSIS = new SkillHolder(4063, 1);
	private static final SkillHolder BLOW = new SkillHolder(4067, 4);
	private static final SkillHolder ORFEN_HEAL = new SkillHolder(4516, 1);
	
	// Spawn locations (nest and roaming positions).
	private static final Location[] ORFEN_SPAWN_LOCATIONS =
	{
		new Location(43728, 17220, -4342),
		new Location(55024, 17368, -5412),
		new Location(53504, 21248, -5486),
		new Location(53248, 24576, -5262)
	};
	
	// Dialog lines.
	private static final String[] ORFEN_MESSAGES =
	{
		"$s1. Stop kidding yourself about your own powerlessness!",
		"$s1. I'll make you feel what true fear is!",
		"You're really stupid to have challenged me. $s1! Get ready!",
		"$s1. Do you think that's going to work?!"
	};
	
	// Runtime flags and collections.
	private static final Collection<Attackable> MINIONS = ConcurrentHashMap.newKeySet();
	private static boolean _hasTeleported;
	private static BossZone ZONE;
	
	/**
	 * Private constructor for the {@code Orfen} class.<br>
	 * Initializes boss IDs and faction relations.<br>
	 * Sets up the initial spawn state based on current status.<br>
	 * Handles immediate respawn or timer initialization.
	 */
	private Orfen()
	{
		addSkillSeeId(ORFEN_NPC_ID);
		addFactionCallId(ORFEN_NPC_ID, RAIKEL_LEOS_NPC_ID, RIBA_IREN_NPC_ID);
		addAttackId(ORFEN_NPC_ID, RAIKEL_LEOS_NPC_ID, RIBA_IREN_NPC_ID);
		addKillId(ORFEN_NPC_ID);
		
		_hasTeleported = false;
		ZONE = GrandBossManager.getInstance().getZone(ORFEN_SPAWN_LOCATIONS[0]);
		
		final GrandBossManager bossManager = GrandBossManager.getInstance();
		final StatSet info = bossManager.getStatSet(ORFEN_NPC_ID);
		if (bossManager.getStatus(ORFEN_NPC_ID) == STATUS_DEAD)
		{
			// Load the unlock date and time for Orfen from DB.
			final long remainingMillis = info.getLong("respawn_time") - System.currentTimeMillis();
			
			// If Orfen is locked until a certain time, start unlock timer if time has not yet expired.
			if (remainingMillis > 0)
			{
				startScriptTimer(EVENT_ORFEN_UNLOCK, remainingMillis);
			}
			else
			{
				// Respawn time has already elapsed while the server was offline. Spawn Orfen immediately.
				final int randomIndex = getRandom(10);
				Location spawnLocation;
				if (randomIndex < 4)
				{
					spawnLocation = ORFEN_SPAWN_LOCATIONS[1];
				}
				else if (randomIndex < 7)
				{
					spawnLocation = ORFEN_SPAWN_LOCATIONS[2];
				}
				else
				{
					spawnLocation = ORFEN_SPAWN_LOCATIONS[3];
				}
				
				final GrandBoss orfen = (GrandBoss) addSpawn(ORFEN_NPC_ID, spawnLocation, false, 0);
				bossManager.setStatus(ORFEN_NPC_ID, STATUS_ALIVE);
				spawnBoss(orfen);
			}
		}
		else
		{
			final int locX = info.getInt("loc_x");
			final int locY = info.getInt("loc_y");
			final int locZ = info.getInt("loc_z");
			final int heading = info.getInt("heading");
			final double hp = info.getDouble("currentHP");
			final double mp = info.getDouble("currentMP");
			
			final GrandBoss orfen = (GrandBoss) addSpawn(ORFEN_NPC_ID, locX, locY, locZ, heading, false, 0);
			orfen.setCurrentHpMp(hp, mp);
			spawnBoss(orfen);
		}
	}
	
	/**
	 * Handles specific logic for various boss events.<br>
	 * This method processes actions like spawning the boss, checking positions, and managing minions.
	 * @param event The name of the event to process.
	 * @param npc The {@code Npc} instance involved in the event.
	 * @param player The {@code Player} instance involved in the event.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case EVENT_ORFEN_UNLOCK:
			{
				final int randomIndex = getRandom(10);
				final Location spawnLocation;
				if (randomIndex < 4)
				{
					spawnLocation = ORFEN_SPAWN_LOCATIONS[1];
				}
				else if (randomIndex < 7)
				{
					spawnLocation = ORFEN_SPAWN_LOCATIONS[2];
				}
				else
				{
					spawnLocation = ORFEN_SPAWN_LOCATIONS[3];
				}
				
				final GrandBoss orfen = (GrandBoss) addSpawn(ORFEN_NPC_ID, spawnLocation, false, 0);
				GrandBossManager.getInstance().setStatus(ORFEN_NPC_ID, STATUS_ALIVE);
				spawnBoss(orfen);
				break;
			}
			case EVENT_CHECK_ORFEN_POSITION:
			{
				if ((_hasTeleported && (npc.getCurrentHp() > (npc.getMaxHp() * ORFEN_RETURN_HP_FRACTION))) || (!ZONE.isInsideZone(npc) && !_hasTeleported))
				{
					setSpawnPoint(npc, getRandom(3) + 1);
					_hasTeleported = false;
				}
				else if (_hasTeleported && !ZONE.isInsideZone(npc))
				{
					setSpawnPoint(npc, 0);
				}
				break;
			}
			case EVENT_CHECK_MINION_LOCATION:
			{
				for (Attackable minion : MINIONS)
				{
					if (!npc.isInsideRadius2D(minion, MINION_FOLLOW_RADIUS))
					{
						minion.teleToLocation(npc.getLocation());
						minion.clearAggroList();
					}
				}
				break;
			}
			case EVENT_DESPAWN_MINIONS:
			{
				for (Attackable minion : MINIONS)
				{
					if (minion != null)
					{
						minion.decayMe();
					}
				}
				
				MINIONS.clear();
				break;
			}
			case EVENT_SPAWN_MINION:
			{
				final Attackable minion = addSpawn(RAIKEL_LEOS_NPC_ID, npc.getX(), npc.getY(), npc.getZ(), 0, false, 0).asAttackable();
				minion.setIsRaidMinion(true);
				MINIONS.add(minion);
				break;
			}
		}
	}
	
	/**
	 * Sets the spawn location for a specific {@code Npc}.<br>
	 * This method updates the {@code Spawn} location and teleports the entity.<br>
	 * It also resets the aggro list and sets the AI to idle.
	 * @param npc The {@code Npc} instance to move.
	 * @param index The index of the spawn location in the internal array.
	 */
	public void setSpawnPoint(Npc npc, int index)
	{
		npc.asAttackable().clearAggroList();
		npc.getAI().setIntentionIdle();
		
		final Spawn spawn = npc.getSpawn();
		spawn.setLocation(ORFEN_SPAWN_LOCATIONS[index]);
		npc.teleToLocation(ORFEN_SPAWN_LOCATIONS[index], false);
	}
	
	/**
	 * Spawns the boss into the game world.<br>
	 * Registers the {@code GrandBoss} with the manager and plays a sound.<br>
	 * This method also spawns four minions around the boss location.<br>
	 * It starts timers to monitor both the boss and minion positions.
	 * @param npc The {@code GrandBoss} instance to spawn.
	 */
	public void spawnBoss(GrandBoss npc)
	{
		GrandBossManager.getInstance().addBoss(npc);
		final int x = npc.getX();
		final int y = npc.getY();
		final int z = npc.getZ();
		npc.broadcastPacket(new PlaySound(1, "BS01_A", 1, npc.getObjectId(), x, y, z));
		
		startScriptTimer(EVENT_CHECK_ORFEN_POSITION, CHECK_POSITION_INTERVAL_MS, npc, true);
		
		// Spawn minions.
		final int bossX = x;
		final int bossY = y;
		final int bossZ = z;
		
		Attackable minion;
		
		minion = addSpawn(RAIKEL_LEOS_NPC_ID, bossX + 100, bossY + 100, bossZ, 0, false, 0).asAttackable();
		minion.setIsRaidMinion(true);
		MINIONS.add(minion);
		
		minion = addSpawn(RAIKEL_LEOS_NPC_ID, bossX + 100, bossY - 100, bossZ, 0, false, 0).asAttackable();
		minion.setIsRaidMinion(true);
		MINIONS.add(minion);
		
		minion = addSpawn(RAIKEL_LEOS_NPC_ID, bossX - 100, bossY + 100, bossZ, 0, false, 0).asAttackable();
		minion.setIsRaidMinion(true);
		MINIONS.add(minion);
		
		minion = addSpawn(RAIKEL_LEOS_NPC_ID, bossX - 100, bossY - 100, bossZ, 0, false, 0).asAttackable();
		minion.setIsRaidMinion(true);
		MINIONS.add(minion);
		
		startScriptTimer(EVENT_CHECK_MINION_LOCATION, CHECK_MINION_INTERVAL_MS, npc, true);
	}
	
	/**
	 * Handles the reaction of the NPC when it sees a specific skill being used.<br>
	 * This method checks if the NPC should teleport to and attack the caster.<br>
	 * It triggers a voice message and casts a paralysis skill on the target.
	 * @param npc The {@code Npc} instance reacting to the skill.
	 * @param caster The {@code Player} who cast the skill.
	 * @param skill The {@code Skill} object being used by the player.
	 * @param targets A list of {@code WorldObject} instances targeted by the skill.
	 * @param isSummon A boolean indicating if the skill was cast by a summon.
	 */
	@Override
	public void onSkillSee(Npc npc, Player caster, Skill skill, List<WorldObject> targets, boolean isSummon)
	{
		if (npc.isDead())
		{
			return;
		}
		
		final Creature originalCaster = isSummon ? caster.getSummon() : caster;
		if ((skill.getEffectPoint() > 0) && (getRandom(SKILL_SEE_REACTION_CHANCE) == 0) && npc.isInsideRadius2D(originalCaster, TELEPORT_SKILL_MAX_RANGE))
		{
			final int messageIndex = getRandom(4);
			final String messageText = ORFEN_MESSAGES[messageIndex].replace("$s1", caster.getName());
			final NpcSay packet = new NpcSay(npc.getObjectId(), ChatType.NPC_GENERAL, npc.getId(), messageText);
			npc.broadcastPacket(packet);
			
			originalCaster.teleToLocation(npc.getLocation());
			npc.setTarget(originalCaster);
			npc.doCast(PARALYSIS.getSkill());
		}
	}
	
	/**
	 * Handles specific faction-based interactions between NPCs.<br>
	 * This method triggers special skills or behaviors based on which NPC calls another.<br>
	 * It checks for specific IDs to perform healing or attacking actions.
	 * @param npc The {@code Npc} that will perform the action.
	 * @param caller The {@code Npc} that initiated the call.
	 * @param attacker The {@code Player} who is currently attacking.
	 * @param isSummon A boolean indicating if the action involves a summon.
	 */
	@Override
	public void onFactionCall(Npc npc, Npc caller, Player attacker, boolean isSummon)
	{
		if ((caller == null) || (npc == null) || npc.isCastingNow())
		{
			return;
		}
		
		final int npcId = npc.getId();
		final int callerId = caller.getId();
		if ((npcId == RAIKEL_LEOS_NPC_ID) && (getRandom(RAIKEL_FACTION_SKILL_CHANCE) == 0))
		{
			npc.setTarget(attacker);
			npc.doCast(BLOW.getSkill());
		}
		else if (npcId == RIBA_IREN_NPC_ID)
		{
			int healChance = 1;
			if (callerId == ORFEN_NPC_ID)
			{
				healChance = RIBA_IREN_ORFEN_HEAL_CHANCE;
			}
			
			if ((callerId != RIBA_IREN_NPC_ID) && (caller.getCurrentHp() < (caller.getMaxHp() / 2.0)) && (getRandom(RIBA_IREN_BASE_HEAL_CHANCE) < healChance))
			{
				npc.getAI().setIntentionIdle();
				npc.setTarget(caller);
				npc.doCast(ORFEN_HEAL.getSkill());
			}
		}
	}
	
	/**
	 * Handles the logic when an {@code Npc} is attacked by a {@code Player}.<br>
	 * It checks health thresholds to trigger teleportation or healing skills.
	 * @param npc The {@code Npc} being attacked.
	 * @param attacker The {@code Player} performing the attack.
	 * @param damage The amount of damage dealt in the attack.
	 * @param isSummon Whether the attack was performed by a summoned unit.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		if (npc.isDead())
		{
			return;
		}
		
		final int npcId = npc.getId();
		if (npcId == ORFEN_NPC_ID)
		{
			if (!_hasTeleported && ((npc.getCurrentHp() - damage) < (npc.getMaxHp() * ORFEN_TELEPORT_HP_FRACTION)))
			{
				_hasTeleported = true;
				setSpawnPoint(npc, 0);
			}
			else if (npc.isInsideRadius2D(attacker, TELEPORT_SKILL_MAX_RANGE) && !npc.isInsideRadius2D(attacker, TELEPORT_SKILL_MIN_RANGE) && (getRandom(ORFEN_ATTACK_TELEPORT_CHANCE) == 0))
			{
				final int messageIndex = getRandom(3);
				final String messageText = ORFEN_MESSAGES[messageIndex].replace("$s1", attacker.getName());
				final NpcSay packet = new NpcSay(npc.getObjectId(), ChatType.NPC_GENERAL, npcId, messageText);
				npc.broadcastPacket(packet);
				
				attacker.teleToLocation(npc.getLocation());
				npc.setTarget(attacker);
				npc.doCast(PARALYSIS.getSkill());
			}
		}
		else if ((npcId == RIBA_IREN_NPC_ID) && !npc.isCastingNow() && ((npc.getCurrentHp() - damage) < (npc.getMaxHp() * RIBA_IREN_HEAL_HP_FRACTION)))
		{
			npc.setTarget(attacker);
			npc.doCast(ORFEN_HEAL.getSkill());
		}
	}
	
	/**
	 * Handles the logic when an {@code Npc} is killed.<br>
	 * This method updates the boss status and schedules the next respawn time.<br>
	 * It also manages quest timers and minion spawning states.
	 * @param npc The {@code Npc} that was killed.
	 * @param killer The {@code Player} who dealt the killing blow.
	 * @param isSummon Indicates if the kill was performed by a summon.
	 */
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		final int npcId = npc.getId();
		if (npcId == ORFEN_NPC_ID)
		{
			npc.broadcastPacket(new PlaySound(1, "BS02_D", 1, npc.getObjectId(), npc.getX(), npc.getY(), npc.getZ()));
			GrandBossManager.getInstance().setStatus(ORFEN_NPC_ID, STATUS_DEAD);
			
			final long baseIntervalMillis = GrandBossConfig.ORFEN_SPAWN_INTERVAL * MILLIS_PER_HOUR;
			final long randomRangeMillis = GrandBossConfig.ORFEN_SPAWN_RANDOM * MILLIS_PER_HOUR;
			final long respawnTime = baseIntervalMillis + getRandom(-randomRangeMillis, randomRangeMillis);
			
			// Next respawn time.
			final long nextRespawnTime = System.currentTimeMillis() + respawnTime;
			LOGGER.info("Orfen will respawn at: " + TimeUtil.getDateTimeString(nextRespawnTime));
			
			startScriptTimer(EVENT_ORFEN_UNLOCK, respawnTime);
			
			// Save respawn time so that the info is maintained past reboots.
			final StatSet info = GrandBossManager.getInstance().getStatSet(ORFEN_NPC_ID);
			info.set("respawn_time", nextRespawnTime);
			GrandBossManager.getInstance().setStatSet(ORFEN_NPC_ID, info);
			
			cancelScriptTimer(EVENT_CHECK_MINION_LOCATION, npc);
			cancelScriptTimer(EVENT_CHECK_ORFEN_POSITION, npc);
			startScriptTimer(EVENT_DESPAWN_MINIONS, MINION_DESPAWN_DELAY_MS);
			cancelScriptTimers(EVENT_SPAWN_MINION);
		}
		else if ((GrandBossManager.getInstance().getStatus(ORFEN_NPC_ID) == STATUS_ALIVE) && (npcId == RAIKEL_LEOS_NPC_ID))
		{
			MINIONS.remove(npc.asAttackable());
			startScriptTimer(EVENT_SPAWN_MINION, MINION_RESPAWN_DELAY_MS, npc);
		}
	}
	
	/**
	 * This method serves as the entry point for the {@code Orfen} class.<br>
	 * It initializes a new instance of the {@code Orfen} handler.
	 * @param args The command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new Orfen();
	}
}
