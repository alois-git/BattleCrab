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
package ai.bosses.Valakas;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Logger;

import org.l2jmobius.commons.time.TimeUtil;
import org.l2jmobius.gameserver.config.GrandBossConfig;
import org.l2jmobius.gameserver.data.xml.SkillData;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Playable;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.enums.player.MountType;
import org.l2jmobius.gameserver.entity.actor.instance.GrandBoss;
import org.l2jmobius.gameserver.entity.zone.type.BossZone;
import org.l2jmobius.gameserver.entity.zone.type.NoRestartZone;
import org.l2jmobius.gameserver.geoengine.GeoEngine;
import org.l2jmobius.gameserver.managers.GrandBossManager;
import org.l2jmobius.gameserver.managers.ZoneManager;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.BuffInfo;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;
import org.l2jmobius.gameserver.network.serverpackets.ExShowScreenMessage;
import org.l2jmobius.gameserver.network.serverpackets.PlaySound;
import org.l2jmobius.gameserver.network.serverpackets.SocialAction;
import org.l2jmobius.gameserver.network.serverpackets.SpecialCamera;
import org.l2jmobius.gameserver.util.LocationUtil;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class serves as the AI handler for the {@code Valakas} grand boss.<br>
 * It manages lair access, cinematics, and complex combat mechanics like skill rotation and HP-based regeneration. The class also handles state persistence, Fire Dragon spawning, and zone management logic.
 * @author BazookaRpm
 */
public class Valakas extends Script
{
	// Logger.
	private static final Logger LOGGER = Logger.getLogger(Valakas.class.getName());
	
	// NPCs.
	private static final int VALAKAS = 29028;
	private static final int TELEPORT_CUBE = 31759;
	
	// Skills.
	private static final int SKILL_REGEN_ID = 4691;
	private static final SkillHolder SKILL_LAVA_SKIN = new SkillHolder(4680, 1);
	private static final SkillHolder SKILL_ANTI_STRIDER = new SkillHolder(4258, 1);
	
	private static final SkillHolder[] SKILL_TABLE_REGULAR =
	{
		new SkillHolder(4681, 1), // Valakas Trample.
		new SkillHolder(4682, 1), // Valakas Trample.
		new SkillHolder(4683, 1), // Valakas Dragon Breath.
		new SkillHolder(4689, 1), // Valakas Fear (level 1 used only).
	};
	
	private static final SkillHolder[] SKILL_TABLE_LOW_HP =
	{
		new SkillHolder(4681, 1), // Valakas Trample.
		new SkillHolder(4682, 1), // Valakas Trample.
		new SkillHolder(4683, 1), // Valakas Dragon Breath.
		new SkillHolder(4689, 1), // Valakas Fear (level 1 used only).
		new SkillHolder(4690, 1), // Valakas Meteor Storm.
	};
	
	private static final SkillHolder[] SKILL_TABLE_AOE =
	{
		new SkillHolder(4683, 1), // Valakas Dragon Breath.
		new SkillHolder(4684, 1), // Valakas Dragon Breath.
		new SkillHolder(4685, 1), // Valakas Tail Stomp.
		new SkillHolder(4686, 1), // Valakas Tail Stomp.
		new SkillHolder(4688, 1), // Valakas Stun.
		new SkillHolder(4689, 1), // Valakas Fear (level 1 used only).
		new SkillHolder(4690, 1), // Valakas Meteor Storm.
	};
	
	// Status.
	private static final byte STATUS_DORMANT = 0; // Spawned, no one inside, entry open.
	private static final byte STATUS_WAITING = 1; // Player entered, entry open, cinematic pending.
	private static final byte STATUS_FIGHTING = 2; // In combat, entry locked.
	private static final byte STATUS_DEAD = 3; // Dead, entry locked.
	
	// Zones.
	private static final int ZONE_ID_LAIR = 12010;
	private static final int ZONE_ID_GROUND = 13010;
	private static final BossZone ZONE_LAIR = ZoneManager.getInstance().getZoneById(ZONE_ID_LAIR, BossZone.class);
	private static final NoRestartZone ZONE_GROUND = ZoneManager.getInstance().getZoneById(ZONE_ID_GROUND, NoRestartZone.class);
	
	// Locations.
	private static final Location[] TELEPORT_CUBE_LOCATIONS =
	{
		new Location(214880, -116144, -1644),
		new Location(213696, -116592, -1644),
		new Location(212112, -116688, -1644),
		new Location(211184, -115472, -1664),
		new Location(210336, -114592, -1644),
		new Location(211360, -113904, -1644),
		new Location(213152, -112352, -1644),
		new Location(214032, -113232, -1644),
		new Location(214752, -114592, -1644),
		new Location(209824, -115568, -1421),
		new Location(210528, -112192, -1403),
		new Location(213120, -111136, -1408),
		new Location(215184, -111504, -1392),
		new Location(215456, -117328, -1392),
		new Location(213200, -118160, -1424)
	};
	
	private static final Location LOC_VALAKAS_HIDE = new Location(220963, -104895, -1620);
	private static final Location LOC_EJECT_ATTACKER = new Location(150037, -57255, -2976);
	private static final Location LOC_VALAKAS_LAIR = new Location(212852, -114842, -1632);
	private static final Location LOC_VALAKAS_REGEN = new Location(-105200, -253104, -15264);
	
	// Events.
	private static final String EVT_START = "VALAKAS_START_ENCOUNTER";
	private static final String EVT_REGEN_TICK = "VALAKAS_REGEN_TICK";
	private static final String EVT_SKILL_TICK = "VALAKAS_SKILL_TICK";
	private static final String EVT_BROADCAST_SPAWN = "VALAKAS_BROADCAST_SPAWN";
	private static final String EVT_UNLOCK = "VALAKAS_UNLOCK";
	private static final String EVT_REMOVE_PLAYERS = "VALAKAS_REMOVE_PLAYERS";
	private static final String EVT_SPAWN_STEP_1 = "VALAKAS_SPAWN_1";
	private static final String EVT_SPAWN_STEP_2 = "VALAKAS_SPAWN_2";
	private static final String EVT_SPAWN_STEP_3 = "VALAKAS_SPAWN_3";
	private static final String EVT_SPAWN_STEP_4 = "VALAKAS_SPAWN_4";
	private static final String EVT_SPAWN_STEP_5 = "VALAKAS_SPAWN_5";
	private static final String EVT_SPAWN_STEP_6 = "VALAKAS_SPAWN_6";
	private static final String EVT_SPAWN_STEP_7 = "VALAKAS_SPAWN_7";
	private static final String EVT_SPAWN_STEP_8 = "VALAKAS_SPAWN_8";
	private static final String EVT_SPAWN_STEP_9 = "VALAKAS_SPAWN_9";
	private static final String EVT_SPAWN_STEP_10 = "VALAKAS_SPAWN_10";
	private static final String EVT_DIE_STEP_1 = "VALAKAS_DIE_1";
	private static final String EVT_DIE_STEP_2 = "VALAKAS_DIE_2";
	private static final String EVT_DIE_STEP_3 = "VALAKAS_DIE_3";
	private static final String EVT_DIE_STEP_4 = "VALAKAS_DIE_4";
	private static final String EVT_DIE_STEP_5 = "VALAKAS_DIE_5";
	private static final String EVT_DIE_STEP_6 = "VALAKAS_DIE_6";
	private static final String EVT_DIE_STEP_7 = "VALAKAS_DIE_7";
	private static final String EVT_DIE_STEP_8 = "VALAKAS_DIE_8";
	
	// Timings.
	private static final long MILLIS_PER_HOUR = 3600000L;
	private static final long INACTIVITY_TIMEOUT = 900000L; // 15 minutes.
	private static final long REGEN_TICK_DELAY = 60000L;
	private static final long SKILL_TICK_DELAY = 2000L;
	private static final long TELEPORT_CUBE_LIFETIME = 900000L;
	private static final long BROADCAST_SPAWN_DELAY = 100L;
	private static final long SPAWN_STEP_1_DELAY = 1700L;
	private static final long SPAWN_STEP_2_DELAY = 3200L;
	private static final long SPAWN_STEP_3_DELAY = 6500L;
	private static final long SPAWN_STEP_4_DELAY = 9400L;
	private static final long SPAWN_STEP_5_DELAY = 12100L;
	private static final long SPAWN_STEP_6_DELAY = 12430L;
	private static final long SPAWN_STEP_7_DELAY = 15430L;
	private static final long SPAWN_STEP_8_DELAY = 16830L;
	private static final long SPAWN_STEP_9_DELAY = 23530L;
	private static final long SPAWN_STEP_10_DELAY = 26000L;
	private static final long DIE_STEP_1_DELAY = 300L;
	private static final long DIE_STEP_2_DELAY = 600L;
	private static final long DIE_STEP_3_DELAY = 3800L;
	private static final long DIE_STEP_4_DELAY = 8200L;
	private static final long DIE_STEP_5_DELAY = 8700L;
	private static final long DIE_STEP_6_DELAY = 13300L;
	private static final long DIE_STEP_7_DELAY = 14000L;
	private static final long DIE_STEP_8_DELAY = 16500L;
	
	// Runtime state.
	private GrandBoss _valakas;
	private Playable _currentTarget;
	private long _lastAttackTime;
	
	/**
	 * Private constructor for the {@code Valakas} class.<br>
	 * This method initializes the boss by registering necessary IDs.<br>
	 * It also handles spawning logic based on the current boss status.
	 */
	private Valakas()
	{
		addAttackId(VALAKAS);
		addKillId(VALAKAS);
		addSpawnId(VALAKAS);
		addSpellFinishedId(VALAKAS);
		
		final GrandBossManager bossManager = GrandBossManager.getInstance();
		final StatSet info = bossManager.getStatSet(VALAKAS);
		final int status = bossManager.getStatus(VALAKAS);
		
		if (status == STATUS_DEAD)
		{
			final long respawnTime = info.getLong("respawn_time");
			final long remaining = respawnTime - System.currentTimeMillis();
			if (remaining > 0)
			{
				startScriptTimer(EVT_UNLOCK, remaining);
			}
			else
			{
				spawnDormantValakas();
			}
		}
		else
		{
			final int locX = info.getInt("loc_x");
			final int locY = info.getInt("loc_y");
			final int locZ = info.getInt("loc_z");
			final int heading = info.getInt("heading");
			final double currentHp = info.getDouble("currentHP");
			final double currentMp = info.getDouble("currentMP");
			
			_valakas = (GrandBoss) addSpawn(VALAKAS, locX, locY, locZ, heading, false, 0);
			bossManager.addBoss(_valakas);
			_valakas.setCurrentHpMp(currentHp, currentMp);
			_valakas.setRunning();
			
			if (status == STATUS_FIGHTING)
			{
				_lastAttackTime = System.currentTimeMillis();
				startScriptTimer(EVT_REGEN_TICK, REGEN_TICK_DELAY, _valakas, true);
				startScriptTimer(EVT_SKILL_TICK, SKILL_TICK_DELAY, _valakas, true);
			}
			else
			{
				_valakas.teleToLocation(LOC_VALAKAS_HIDE);
				_valakas.setInvul(true);
				_valakas.getAI().setIntentionIdle();
				
				if (status == STATUS_WAITING)
				{
					final long waitMillis = GrandBossConfig.VALAKAS_WAIT_TIME * 60000L;
					startScriptTimer(EVT_START, waitMillis, _valakas);
				}
			}
		}
	}
	
	/**
	 * Processes specific game events for the boss.<br>
	 * This method handles logic for spawning steps, combat ticks, and death sequences.<br>
	 * It routes different event types to their corresponding handler methods.
	 * @param event The name of the event to process.
	 * @param npc The {@code Npc} instance associated with the event.
	 * @param player The {@code Player} instance involved in the event.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if (event == null)
		{
			return;
		}
		
		if (npc != null)
		{
			switch (event)
			{
				case EVT_START:
				{
					handleEncounterStart(npc);
					break;
				}
				case EVT_REGEN_TICK:
				{
					handleRegenTick(npc);
					break;
				}
				case EVT_SKILL_TICK:
				{
					handleSkillTick(npc);
					break;
				}
				case EVT_BROADCAST_SPAWN:
				{
					broadcastSpawnIntro(npc);
					break;
				}
				case EVT_SPAWN_STEP_1:
				{
					handleSpawnStep1(npc);
					break;
				}
				case EVT_SPAWN_STEP_2:
				{
					handleSpawnStep2(npc);
					break;
				}
				case EVT_SPAWN_STEP_3:
				{
					handleSpawnStep3(npc);
					break;
				}
				case EVT_SPAWN_STEP_4:
				{
					handleSpawnStep4(npc);
					break;
				}
				case EVT_SPAWN_STEP_5:
				{
					handleSpawnStep5(npc);
					break;
				}
				case EVT_SPAWN_STEP_6:
				{
					handleSpawnStep6(npc);
					break;
				}
				case EVT_SPAWN_STEP_7:
				{
					handleSpawnStep7(npc);
					break;
				}
				case EVT_SPAWN_STEP_8:
				{
					handleSpawnStep8(npc);
					break;
				}
				case EVT_SPAWN_STEP_9:
				{
					handleSpawnStep9(npc);
					break;
				}
				case EVT_SPAWN_STEP_10:
				{
					handleSpawnStep10(npc);
					break;
				}
				case EVT_DIE_STEP_1:
				{
					handleDieStep1(npc);
					break;
				}
				case EVT_DIE_STEP_2:
				{
					handleDieStep2(npc);
					break;
				}
				case EVT_DIE_STEP_3:
				{
					handleDieStep3(npc);
					break;
				}
				case EVT_DIE_STEP_4:
				{
					handleDieStep4(npc);
					break;
				}
				case EVT_DIE_STEP_5:
				{
					handleDieStep5(npc);
					break;
				}
				case EVT_DIE_STEP_6:
				{
					handleDieStep6(npc);
					break;
				}
				case EVT_DIE_STEP_7:
				{
					handleDieStep7(npc);
					break;
				}
				case EVT_DIE_STEP_8:
				{
					handleDieStep8(npc);
					break;
				}
				default:
				{
					break;
				}
			}
		}
		else
		{
			switch (event)
			{
				case EVT_UNLOCK:
				{
					spawnDormantValakas();
					break;
				}
				case EVT_REMOVE_PLAYERS:
				{
					oustPlayersFromLair();
					break;
				}
				default:
				{
					break;
				}
			}
		}
	}
	
	/**
	 * This method is called when an {@code Npc} spawns.<br>
	 * It configures the initial behavior of the spawned entity.<br>
	 * The NPC is prevented from returning to its spawn point.<br>
	 * Random walking is disabled for this NPC.
	 * @param npc The {@code Npc} instance that was just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		if (npc == null)
		{
			return;
		}
		
		npc.asAttackable().setCanReturnToSpawnPoint(false);
		npc.setRandomWalking(false);
	}
	
	/**
	 * Handles the logic triggered when an {@code Npc} is attacked by a {@code Player}.<br>
	 * This method checks for zone requirements and boss status before processing the attack.<br>
	 * It also handles specific mechanics like anti-strider skills.
	 * @param npc The {@code Npc} being attacked.
	 * @param attacker The {@code Player} performing the attack.
	 * @param damage The amount of damage dealt to the {@code Npc}.
	 * @param isSummon Indicates if the attack was performed by a summon.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		if ((npc == null) || (attacker == null))
		{
			return;
		}
		
		if ((ZONE_LAIR != null) && !ZONE_LAIR.isInsideZone(attacker))
		{
			attacker.doDie(attacker);
			return;
		}
		
		if (npc.isInvul())
		{
			return;
		}
		
		if (GrandBossManager.getInstance().getStatus(VALAKAS) != STATUS_FIGHTING)
		{
			attacker.teleToLocation(LOC_EJECT_ATTACKER);
			return;
		}
		
		if ((attacker.getMountType() == MountType.STRIDER) && !attacker.isAffectedBySkill(SKILL_ANTI_STRIDER.getSkillId()))
		{
			npc.setTarget(attacker);
			npc.doCast(SKILL_ANTI_STRIDER.getSkill());
		}
		
		_lastAttackTime = System.currentTimeMillis();
	}
	
	/**
	 * This method is called when an {@code Npc} is killed by a {@code Player}.<br>
	 * It cancels active timers and triggers the death sequence for the boss.<br>
	 * It also calculates and schedules the next respawn time for the boss.
	 * @param npc The {@code Npc} that was defeated.
	 * @param killer The {@code Player} who dealt the killing blow.
	 * @param isSummon Indicates if the kill was performed by a summon.
	 */
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		if (npc == null)
		{
			return;
		}
		
		cancelScriptTimer(EVT_REGEN_TICK, npc);
		cancelScriptTimer(EVT_SKILL_TICK, npc);
		
		if (ZONE_LAIR != null)
		{
			ZONE_LAIR.broadcastPacket(new PlaySound(1, "B03_D", 0, 0, 0, 0, 0));
			ZONE_LAIR.broadcastPacket(new SpecialCamera(npc, 1200, 20, -10, 0, 10000, 13000, 0, 0, 0, 0, 0));
		}
		
		startScriptTimer(EVT_DIE_STEP_1, DIE_STEP_1_DELAY, npc);
		startScriptTimer(EVT_DIE_STEP_2, DIE_STEP_2_DELAY, npc);
		startScriptTimer(EVT_DIE_STEP_3, DIE_STEP_3_DELAY, npc);
		startScriptTimer(EVT_DIE_STEP_4, DIE_STEP_4_DELAY, npc);
		startScriptTimer(EVT_DIE_STEP_5, DIE_STEP_5_DELAY, npc);
		startScriptTimer(EVT_DIE_STEP_6, DIE_STEP_6_DELAY, npc);
		startScriptTimer(EVT_DIE_STEP_7, DIE_STEP_7_DELAY, npc);
		startScriptTimer(EVT_DIE_STEP_8, DIE_STEP_8_DELAY, npc);
		
		GrandBossManager.getInstance().setStatus(VALAKAS, STATUS_DEAD);
		
		final long baseIntervalMillis = GrandBossConfig.VALAKAS_SPAWN_INTERVAL * MILLIS_PER_HOUR;
		final long randomRangeMillis = GrandBossConfig.VALAKAS_SPAWN_RANDOM * MILLIS_PER_HOUR;
		final long respawnDelay = baseIntervalMillis + getRandom(-randomRangeMillis, randomRangeMillis);
		final long nextRespawnTime = System.currentTimeMillis() + respawnDelay;
		
		LOGGER.info("Valakas will respawn at: " + TimeUtil.getDateTimeString(nextRespawnTime));
		
		startScriptTimer(EVT_UNLOCK, respawnDelay);
		
		final StatSet info = GrandBossManager.getInstance().getStatSet(VALAKAS);
		info.set("respawn_time", nextRespawnTime);
		GrandBossManager.getInstance().setStatSet(VALAKAS, info);
	}
	
	/**
	 * Handles the logic executed after a spell is completed.<br>
	 * This method starts a quest timer and checks for specific zone requirements.
	 * @param npc The {@code Npc} that cast the spell.
	 * @param player The {@code Player} who was targeted or involved.
	 * @param skill The {@code Skill} object representing the finished ability.
	 */
	@Override
	public void onSpellFinished(Npc npc, Player player, Skill skill)
	{
		if (npc == null)
		{
			return;
		}
		
		startScriptTimer(EVT_SKILL_TICK, 1000L, npc);
		
		if ((ZONE_GROUND != null) && !ZONE_GROUND.isCharacterInZone(npc) && (_valakas != null))
		{
			_valakas.teleToLocation(LOC_VALAKAS_LAIR);
		}
	}
	
	/**
	 * Initializes the dormant state of the Valakas boss.<br>
	 * This method creates the {@code GrandBoss} instance and moves it to a hidden location.<br>
	 * It sets the boss to an invulnerable state and registers it with the {@code GrandBossManager}.<br>
	 * The status is updated to {@code STATUS_DORMANT}.
	 */
	private void spawnDormantValakas()
	{
		_valakas = (GrandBoss) addSpawn(VALAKAS, LOC_VALAKAS_REGEN, false, 0);
		_valakas.teleToLocation(LOC_VALAKAS_HIDE);
		_valakas.setInvul(true);
		_valakas.setRunning();
		_valakas.getAI().setIntentionIdle();
		
		final GrandBossManager bossManager = GrandBossManager.getInstance();
		bossManager.addBoss(_valakas);
		bossManager.setStatus(VALAKAS, STATUS_DORMANT);
	}
	
	/**
	 * Initializes the start of a new encounter for the boss.<br>
	 * It teleports the {@code Npc} to its lair and sets the initial attack time.<br>
	 * This method also schedules all required spawn sequence timers.
	 * @param npc The {@code Npc} instance representing the boss.
	 */
	private void handleEncounterStart(Npc npc)
	{
		_lastAttackTime = System.currentTimeMillis();
		npc.teleToLocation(LOC_VALAKAS_LAIR);
		
		startScriptTimer(EVT_BROADCAST_SPAWN, BROADCAST_SPAWN_DELAY, npc);
		startScriptTimer(EVT_SPAWN_STEP_1, SPAWN_STEP_1_DELAY, npc);
		startScriptTimer(EVT_SPAWN_STEP_2, SPAWN_STEP_2_DELAY, npc);
		startScriptTimer(EVT_SPAWN_STEP_3, SPAWN_STEP_3_DELAY, npc);
		startScriptTimer(EVT_SPAWN_STEP_4, SPAWN_STEP_4_DELAY, npc);
		startScriptTimer(EVT_SPAWN_STEP_5, SPAWN_STEP_5_DELAY, npc);
		startScriptTimer(EVT_SPAWN_STEP_6, SPAWN_STEP_6_DELAY, npc);
		startScriptTimer(EVT_SPAWN_STEP_7, SPAWN_STEP_7_DELAY, npc);
		startScriptTimer(EVT_SPAWN_STEP_8, SPAWN_STEP_8_DELAY, npc);
		startScriptTimer(EVT_SPAWN_STEP_9, SPAWN_STEP_9_DELAY, npc);
		startScriptTimer(EVT_SPAWN_STEP_10, SPAWN_STEP_10_DELAY, npc);
	}
	
	/**
	 * Handles the regeneration logic for the boss.<br>
	 * Checks if the boss should enter a dormant state based on inactivity.<br>
	 * Casts the appropriate regeneration skill based on current health levels.
	 * @param npc The {@code Npc} instance to process.
	 */
	private void handleRegenTick(Npc npc)
	{
		final GrandBossManager bossManager = GrandBossManager.getInstance();
		if ((bossManager.getStatus(VALAKAS) == STATUS_FIGHTING) && ((_lastAttackTime + INACTIVITY_TIMEOUT) < System.currentTimeMillis()))
		{
			npc.getAI().setIntentionIdle();
			npc.teleToLocation(LOC_VALAKAS_REGEN);
			bossManager.setStatus(VALAKAS, STATUS_DORMANT);
			npc.setCurrentHpMp(npc.getMaxHp(), npc.getMaxMp());
			
			if (ZONE_LAIR != null)
			{
				ZONE_LAIR.oustAllPlayers();
			}
			
			cancelScriptTimer(EVT_REGEN_TICK, npc);
			cancelScriptTimer(EVT_SKILL_TICK, npc);
			return;
		}
		
		final BuffInfo effectInfo = npc.getEffectList().getBuffInfoBySkillId(SKILL_REGEN_ID);
		final int currentRegenLevel = (effectInfo != null) ? effectInfo.getSkill().getLevel() : 0;
		
		final double maxHp = npc.getMaxHp();
		final double currentHp = npc.getCurrentHp();
		
		if ((currentHp < (maxHp / 4.0)) && (currentRegenLevel != 4))
		{
			npc.setTarget(npc);
			npc.doCast(SkillData.getInstance().getSkill(SKILL_REGEN_ID, 4));
		}
		else if ((currentHp < ((maxHp * 2.0) / 4.0)) && (currentRegenLevel != 3))
		{
			npc.setTarget(npc);
			npc.doCast(SkillData.getInstance().getSkill(SKILL_REGEN_ID, 3));
		}
		else if ((currentHp < ((maxHp * 3.0) / 4.0)) && (currentRegenLevel != 2))
		{
			npc.setTarget(npc);
			npc.doCast(SkillData.getInstance().getSkill(SKILL_REGEN_ID, 2));
		}
		else if (currentRegenLevel != 1)
		{
			npc.setTarget(npc);
			npc.doCast(SkillData.getInstance().getSkill(SKILL_REGEN_ID, 1));
		}
	}
	
	/**
	 * Processes the periodic skill logic for a specific NPC.<br>
	 * This method triggers the AI to decide which skills to use.
	 * @param npc The {@code Npc} instance that will perform the actions.
	 */
	private void handleSkillTick(Npc npc)
	{
		callSkillAI(npc);
	}
	
	/**
	 * Sends a sound effect and a social action to all players in the lair.<br>
	 * This method is used to announce the start of the boss encounter.
	 * @param npc The {@code Npc} instance that triggered the broadcast.
	 */
	private void broadcastSpawnIntro(Npc npc)
	{
		if (ZONE_LAIR == null)
		{
			return;
		}
		
		for (Player player : ZONE_LAIR.getPlayersInside())
		{
			player.sendPacket(new PlaySound(1, "BS03_A", 0, 0, 0, 0, 0));
			player.sendPacket(new SocialAction(npc.getObjectId(), 3));
		}
	}
	
	/**
	 * Executes the first step of the spawn sequence for an {@code Npc}.<br>
	 * This method broadcasts a camera movement to all nearby players.
	 * @param npc The {@code Npc} instance currently spawning.
	 */
	private void handleSpawnStep1(Npc npc)
	{
		broadcastCamera(npc, 1800, 180, -1, 1500, 15000, 10000, 0, 0, 1, 0, 0);
	}
	
	/**
	 * Executes the second step of the spawn sequence.<br>
	 * This method broadcasts a camera movement for the {@code Npc}.
	 * @param npc The {@code Npc} instance to update.
	 */
	private void handleSpawnStep2(Npc npc)
	{
		broadcastCamera(npc, 1300, 180, -5, 3000, 15000, 10000, 0, -5, 1, 0, 0);
	}
	
	/**
	 * Executes the third step of the spawn sequence.<br>
	 * This method triggers a camera broadcast for the {@code Npc}.
	 * @param npc The {@code Npc} instance to update.
	 */
	private void handleSpawnStep3(Npc npc)
	{
		broadcastCamera(npc, 500, 180, -8, 600, 15000, 10000, 0, 60, 1, 0, 0);
	}
	
	/**
	 * Executes the fourth step of the spawn sequence.<br>
	 * This method broadcasts a specific camera movement for the {@code Npc}.
	 * @param npc The {@code Npc} instance to update.
	 */
	private void handleSpawnStep4(Npc npc)
	{
		broadcastCamera(npc, 800, 180, -8, 2700, 15000, 10000, 0, 30, 1, 0, 0);
	}
	
	/**
	 * Executes the fifth step of the spawn sequence.<br>
	 * This method broadcasts a camera movement for the {@code Npc}.
	 * @param npc The {@code Npc} instance to update.
	 */
	private void handleSpawnStep5(Npc npc)
	{
		broadcastCamera(npc, 200, 250, 70, 0, 15000, 10000, 30, 80, 1, 0, 0);
	}
	
	/**
	 * Executes the sixth step of the spawn sequence.<br>
	 * This method broadcasts a camera movement for the {@code Npc}.
	 * @param npc The {@code Npc} instance to update.
	 */
	private void handleSpawnStep6(Npc npc)
	{
		broadcastCamera(npc, 1100, 250, 70, 2500, 15000, 10000, 30, 80, 1, 0, 0);
	}
	
	/**
	 * Executes the seventh step of the spawn sequence.<br>
	 * This method broadcasts a specific camera movement for the {@code Npc}.
	 * @param npc The {@code Npc} instance to update.
	 */
	private void handleSpawnStep7(Npc npc)
	{
		broadcastCamera(npc, 700, 150, 30, 0, 15000, 10000, -10, 60, 1, 0, 0);
	}
	
	/**
	 * Executes the eighth step of the spawn sequence.<br>
	 * This method broadcasts a specific camera movement for the {@code Npc}.
	 * @param npc The {@code Npc} instance to update.
	 */
	private void handleSpawnStep8(Npc npc)
	{
		broadcastCamera(npc, 1200, 150, 20, 2900, 15000, 10000, -10, 30, 1, 0, 0);
	}
	
	/**
	 * Executes the ninth step of the spawn sequence.<br>
	 * This method broadcasts a specific camera movement for the {@code Npc}.
	 * @param npc The {@code Npc} instance to update.
	 */
	private void handleSpawnStep9(Npc npc)
	{
		broadcastCamera(npc, 750, 170, -10, 3400, 15000, 4000, 10, -15, 1, 0, 0);
	}
	
	/**
	 * Finalizes the boss spawn sequence.<br>
	 * Sets the status to {@code STATUS_FIGHTING}.<br>
	 * Removes invulnerability from the {@code Npc}.<br>
	 * Starts the regeneration and skill timers.<br>
	 * Sends a special message to heroes if they are in the lair.
	 * @param npc The {@code Npc} instance being processed.
	 */
	private void handleSpawnStep10(Npc npc)
	{
		GrandBossManager.getInstance().setStatus(VALAKAS, STATUS_FIGHTING);
		npc.setInvul(false);
		
		startScriptTimer(EVT_REGEN_TICK, REGEN_TICK_DELAY, npc, true);
		startScriptTimer(EVT_SKILL_TICK, SKILL_TICK_DELAY, npc, true);
		
		if ((ZONE_LAIR != null) && GrandBossConfig.VALAKAS_RECOGNIZE_HERO)
		{
			for (Player player : ZONE_LAIR.getPlayersInside())
			{
				if (player.isHero())
				{
					ZONE_LAIR.broadcastPacket(new ExShowScreenMessage(player.getName() + "!!!! You cannot hope to defeat me with your meager strength.", 2, 4000));
					break;
				}
			}
		}
	}
	
	/**
	 * Executes the first step of the death sequence for an {@code Npc}.<br>
	 * This method broadcasts a camera effect to all nearby players.
	 * @param npc The {@code Npc} instance undergoing the death sequence.
	 */
	private void handleDieStep1(Npc npc)
	{
		broadcastCamera(npc, 2000, 130, -1, 0, 15000, 10000, 0, 0, 1, 1, 0);
	}
	
	/**
	 * Executes the second step of the death sequence for an {@code Npc}.<br>
	 * This method broadcasts a specific camera movement to all players.
	 * @param npc The {@code Npc} instance undergoing the death sequence.
	 */
	private void handleDieStep2(Npc npc)
	{
		broadcastCamera(npc, 1100, 210, -5, 3000, 15000, 10000, -13, 0, 1, 1, 0);
	}
	
	/**
	 * Executes the third step of the death sequence for an {@code Npc}.<br>
	 * This method broadcasts a specific camera effect to all nearby players.
	 * @param npc The {@code Npc} instance undergoing the death sequence.
	 */
	private void handleDieStep3(Npc npc)
	{
		broadcastCamera(npc, 1300, 200, -8, 3000, 15000, 10000, 0, 15, 1, 1, 0);
	}
	
	/**
	 * Executes the fourth step of the death sequence for an {@code Npc}.<br>
	 * This method broadcasts a camera movement to all nearby players.
	 * @param npc The {@code Npc} instance undergoing the death sequence.
	 */
	private void handleDieStep4(Npc npc)
	{
		broadcastCamera(npc, 1000, 190, 0, 500, 15000, 10000, 0, 10, 1, 1, 0);
	}
	
	/**
	 * Executes the fifth step of the death sequence for an {@code Npc}.<br>
	 * This method broadcasts a specific camera effect to all players.
	 * @param npc The {@code Npc} instance undergoing the death sequence.
	 */
	private void handleDieStep5(Npc npc)
	{
		broadcastCamera(npc, 1700, 120, 0, 2500, 15000, 10000, 12, 40, 1, 1, 0);
	}
	
	/**
	 * Executes the sixth step of the death sequence for an {@code Npc}.<br>
	 * This method broadcasts a specific camera effect to all players.
	 * @param npc The {@code Npc} instance undergoing the death sequence.
	 */
	private void handleDieStep6(Npc npc)
	{
		broadcastCamera(npc, 1700, 20, 0, 700, 15000, 10000, 10, 10, 1, 1, 0);
	}
	
	/**
	 * Executes the seventh step of the death sequence for an {@code Npc}.<br>
	 * This method broadcasts a specific camera effect to all players.
	 * @param npc The {@code Npc} instance undergoing the death sequence.
	 */
	private void handleDieStep7(Npc npc)
	{
		broadcastCamera(npc, 1700, 10, 0, 1000, 15000, 10000, 20, 70, 1, 1, 0);
	}
	
	/**
	 * Executes the eighth step of the death sequence for the boss.<br>
	 * This method broadcasts a camera effect to all players.<br>
	 * It also spawns {@code TELEPORT_CUBE} objects at specific locations.<br>
	 * Finally, it starts a timer to remove players after a set duration.
	 * @param npc The {@code Npc} instance undergoing the death sequence.
	 */
	private void handleDieStep8(Npc npc)
	{
		broadcastCamera(npc, 1700, 10, 0, 300, 15000, 250, 20, -20, 1, 1, 0);
		
		for (Location location : TELEPORT_CUBE_LOCATIONS)
		{
			addSpawn(TELEPORT_CUBE, location, false, TELEPORT_CUBE_LIFETIME);
		}
		
		startScriptTimer(EVT_REMOVE_PLAYERS, TELEPORT_CUBE_LIFETIME);
	}
	
	/**
	 * Sends a special camera effect packet to all players in the lair zone.<br>
	 * This method triggers a cinematic camera movement based on the provided coordinates and settings.
	 * @param npc The {@code Npc} entity associated with the camera effect.
	 * @param distance The distance for the camera effect.
	 * @param yaw The horizontal rotation angle.
	 * @param pitch The vertical rotation angle.
	 * @param time The starting time of the animation.
	 * @param duration The total length of the animation.
	 * @param unk An unknown parameter used by the packet.
	 * @param relYaw The relative horizontal rotation.
	 * @param relPitch The relative vertical rotation.
	 * @param isWide A boolean indicating if the camera view is wide.
	 * @param unk2 A second unknown parameter.
	 * @param unk3 A third unknown parameter.
	 */
	private void broadcastCamera(Npc npc, int distance, int yaw, int pitch, int time, int duration, int unk, int relYaw, int relPitch, int isWide, int unk2, int unk3)
	{
		if (ZONE_LAIR == null)
		{
			return;
		}
		
		ZONE_LAIR.broadcastPacket(new SpecialCamera(npc, distance, yaw, pitch, time, duration, unk, relYaw, relPitch, isWide, unk2, unk3));
	}
	
	/**
	 * Removes all players from the lair zone.<br>
	 * This method checks if {@code ZONE_LAIR} is not {@code null}.<br>
	 * If it exists, it calls {@code oustAllPlayers()} on that zone.
	 */
	private void oustPlayersFromLair()
	{
		if (ZONE_LAIR != null)
		{
			ZONE_LAIR.oustAllPlayers();
		}
	}
	
	/**
	 * Determines and executes the next action for the NPC based on its AI logic.<br>
	 * This method selects a target, chooses a skill, and decides whether to cast or move.
	 * @param npc The {@code Npc} instance performing the actions.
	 */
	private void callSkillAI(Npc npc)
	{
		if ((npc == null) || npc.isInvul() || npc.isCastingNow())
		{
			return;
		}
		
		if ((_currentTarget == null) || _currentTarget.isDead() || !npc.isInSurroundingRegion(_currentTarget) || (getRandom(10) == 0))
		{
			_currentTarget = getRandomTarget(npc);
		}
		
		if (_currentTarget == null)
		{
			if (getRandom(10) == 0)
			{
				final int currentX = npc.getX();
				final int currentY = npc.getY();
				final int currentZ = npc.getZ();
				final int nextX = currentX + getRandom(-1400, 1400);
				final int nextY = currentY + getRandom(-1400, 1400);
				
				if (GeoEngine.getInstance().canMoveToTarget(currentX, currentY, currentZ, nextX, nextY, currentZ, npc.getInstanceWorld()))
				{
					npc.getAI().setIntentionMoveTo(new Location(nextX, nextY, currentZ));
				}
			}
			return;
		}
		
		final SkillHolder chosenHolder = getRandomSkill(npc);
		final Skill chosenSkill = (chosenHolder != null) ? chosenHolder.getSkill() : null;
		if (chosenSkill == null)
		{
			return;
		}
		
		final int baseRange = chosenSkill.getCastRange();
		final int effectiveRange = (baseRange < 600) ? 600 : baseRange;
		if (LocationUtil.checkIfInRange(effectiveRange, npc, _currentTarget, true))
		{
			npc.getAI().setIntentionIdle();
			npc.setTarget(_currentTarget);
			npc.doCast(chosenSkill);
		}
		else
		{
			npc.getAI().setIntentionFollow(_currentTarget);
		}
	}
	
	/**
	 * Selects a random skill for the NPC based on its current health and surroundings.<br>
	 * It checks if the NPC is low on health or surrounded by many players to choose the appropriate move.
	 * @param npc The {@code Npc} instance to check for skills.
	 * @return The selected {@code SkillHolder} or {@code null} if the NPC is {@code null}.
	 */
	private SkillHolder getRandomSkill(Npc npc)
	{
		if (npc == null)
		{
			return null;
		}
		
		final double hpRatio = npc.getCurrentHp() / npc.getMaxHp();
		final int hpPercent = (int) (hpRatio * 100);
		
		if ((hpPercent < 75) && (getRandom(150) == 0) && !npc.isAffectedBySkill(SKILL_LAVA_SKIN.getSkillId()))
		{
			return SKILL_LAVA_SKIN;
		}
		
		final int nearbyPlayers = World.getVisibleObjectsInRange(npc, Player.class, 1200).size();
		if (nearbyPlayers >= 20)
		{
			return getRandomEntry(SKILL_TABLE_AOE);
		}
		
		if (hpPercent > 50)
		{
			return getRandomEntry(SKILL_TABLE_REGULAR);
		}
		
		return getRandomEntry(SKILL_TABLE_LOW_HP);
	}
	
	/**
	 * Selects a random valid target for the NPC.<br>
	 * It filters out dead, invisible, or pet entities.
	 * @param npc The {@code Npc} used to determine visibility and range.
	 * @return A random {@code Playable} object or {@code null} if no targets are found.
	 */
	private Playable getRandomTarget(Npc npc)
	{
		if (npc == null)
		{
			return null;
		}
		
		final List<Playable> candidates = new ArrayList<>();
		World.forEachVisibleObject(npc, Playable.class, playable ->
		{
			if ((playable != null) && !playable.isDead() && !playable.isInvisible() && !playable.isPet() && playable.isPlayable())
			{
				candidates.add(playable);
			}
		});
		
		return getRandomEntry(candidates);
	}
	
	/**
	 * Removes the {@code Valakas} instance from the game world.<br>
	 * This method deletes the entity and sets its reference to {@code null}.<br>
	 * It also calls the superclass unload logic.
	 * @param removeFromList Determines if the object should be removed from the internal list.
	 */
	@Override
	public void unload(boolean removeFromList)
	{
		if (_valakas != null)
		{
			_valakas.deleteMe();
			_valakas = null;
		}
		
		super.unload(removeFromList);
	}
	
	/**
	 * This is the main entry point for the {@code Valakas} class.<br>
	 * It initializes a new instance of the {@code Valakas} object.
	 * @param args The command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new Valakas();
	}
}
