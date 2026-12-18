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
package ai.bosses.QueenAnt;

import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.logging.Logger;

import org.l2jmobius.commons.time.TimeUtil;
import org.l2jmobius.gameserver.ai.Intention;
import org.l2jmobius.gameserver.config.GrandBossConfig;
import org.l2jmobius.gameserver.config.NpcConfig;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Playable;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.instance.GrandBoss;
import org.l2jmobius.gameserver.entity.actor.instance.Monster;
import org.l2jmobius.gameserver.entity.zone.type.BossZone;
import org.l2jmobius.gameserver.managers.GrandBossManager;
import org.l2jmobius.gameserver.managers.ZoneManager;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.CommonSkill;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;
import org.l2jmobius.gameserver.network.serverpackets.MagicSkillUse;
import org.l2jmobius.gameserver.network.serverpackets.PlaySound;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the artificial intelligence for the {@code QueenAnt} grand boss.<br>
 * It manages the boss lifecycle, minion healing mechanics, raid curses, and nest constraints.
 * @author BazookaRpm, Mobius
 */
public class QueenAnt extends Script
{
	private static final Logger LOGGER = Logger.getLogger(QueenAnt.class.getName());
	
	// Boss and minion identifiers.
	private static final int QUEEN_ANT_ID = 29001;
	private static final int LARVA_ID = 29002;
	private static final int NURSE_ID = 29003;
	private static final int GUARD_ID = 29004;
	private static final int ROYAL_ID = 29005;
	
	// NPC identifiers array for event registration.
	private static final int[] MONITORED_NPC_IDS =
	{
		QUEEN_ANT_ID,
		LARVA_ID,
		NURSE_ID,
		GUARD_ID,
		ROYAL_ID
	};
	
	// Nest and spawn coordinates.
	private static final int QUEEN_NEST_X = -21610;
	private static final int QUEEN_NEST_Y = 181594;
	private static final int QUEEN_NEST_Z = -5734;
	
	private static final int LARVA_SPAWN_X = -21600;
	private static final int LARVA_SPAWN_Y = 179482;
	private static final int LARVA_SPAWN_Z = -5846;
	
	// Teleport destinations when the boss spawns.
	private static final Location TELEPORT_LOCATION_ONE = new Location(-19480, 187344, -5600);
	private static final Location TELEPORT_LOCATION_TWO = new Location(-17928, 180912, -5520);
	private static final Location TELEPORT_LOCATION_THREE = new Location(-23808, 182368, -5600);
	
	// Boss status flags.
	private static final byte STATUS_ALIVE = 0;
	private static final byte STATUS_DEAD = 1;
	
	// Timed event identifiers.
	private static final String EVENT_HEAL = "heal";
	private static final String EVENT_ACTION = "action";
	private static final String EVENT_QUEEN_UNLOCK = "queen_unlock";
	private static final String EVENT_DISTANCE_CHECK = "DISTANCE_CHECK";
	private static final String EVENT_GUARD_CHECK = "GUARD_CHECK";
	
	// Timers and behavior thresholds.
	private static final int HEAL_INTERVAL_MILLIS = 1000;
	private static final int ACTION_INTERVAL_MILLIS = 10000;
	private static final int DISTANCE_CHECK_INTERVAL_MILLIS = 5000;
	private static final int GUARD_CHECK_INTERVAL_MILLIS = 10000;
	private static final int RAID_CURSE_LEVEL_DIFFERENCE = 8;
	private static final int RAID_CURSE_CAST_TIME_MILLIS = 300;
	
	// Respawn related constants.
	private static final long MILLIS_PER_HOUR = 3600000L;
	private static final int ROYAL_RESPAWN_SECONDS = 360;
	private static final int NURSE_RESPAWN_DELAY_MILLIS = 10000;
	
	// Skill holders.
	private static final SkillHolder NURSE_HEAL_SKILL_ONE = new SkillHolder(4020, 1);
	private static final SkillHolder NURSE_HEAL_SKILL_TWO = new SkillHolder(4024, 1);
	
	// Sound identifiers.
	private static final String SOUND_SPAWN = "BS01_A";
	private static final String SOUND_DEATH = "BS02_D";
	
	// Database field keys.
	private static final String VAR_RESPAWN_TIME = "respawn_time";
	private static final String VAR_HEADING = "heading";
	private static final String VAR_CURRENT_HP = "currentHP";
	private static final String VAR_CURRENT_MP = "currentMP";
	
	// Boss zone.
	private static BossZone _queenNestZone;
	
	// Runtime references.
	private Monster _queenInstance;
	private Monster _larvaInstance;
	private final Set<Monster> _activeNurses = ConcurrentHashMap.newKeySet();
	
	/**
	 * Private constructor for the {@code QueenAnt} class.<br>
	 * This constructor initializes the boss state and handles spawning logic.<br>
	 * It checks if the boss is alive or needs to be respawned based on its status.
	 */
	private QueenAnt()
	{
		addSpawnId(MONITORED_NPC_IDS);
		addKillId(MONITORED_NPC_IDS);
		addAggroRangeEnterId(MONITORED_NPC_IDS);
		addFactionCallId(NURSE_ID);
		
		_queenNestZone = ZoneManager.getInstance().getZoneById(12012, BossZone.class);
		
		final GrandBossManager bossManager = GrandBossManager.getInstance();
		final StatSet bossInfo = bossManager.getStatSet(QUEEN_ANT_ID);
		final int currentStatus = bossManager.getStatus(QUEEN_ANT_ID);
		
		if (currentStatus == STATUS_DEAD)
		{
			final long respawnTime = bossInfo.getLong(VAR_RESPAWN_TIME);
			final long remainingDelay = respawnTime - System.currentTimeMillis();
			if (remainingDelay > 0)
			{
				startScriptTimer(EVENT_QUEEN_UNLOCK, remainingDelay);
			}
			else
			{
				final GrandBoss queen = (GrandBoss) addSpawn(QUEEN_ANT_ID, QUEEN_NEST_X, QUEEN_NEST_Y, QUEEN_NEST_Z, 0, false, 0);
				bossManager.setStatus(QUEEN_ANT_ID, STATUS_ALIVE);
				spawnBoss(queen);
			}
		}
		else
		{
			final int heading = bossInfo.getInt(VAR_HEADING);
			final double storedHp = bossInfo.getDouble(VAR_CURRENT_HP);
			final double storedMp = bossInfo.getDouble(VAR_CURRENT_MP);
			
			int locX = bossInfo.getInt("loc_x");
			int locY = bossInfo.getInt("loc_y");
			int locZ = bossInfo.getInt("loc_z");
			if (!_queenNestZone.isInsideZone(locX, locY, locZ))
			{
				locX = QUEEN_NEST_X;
				locY = QUEEN_NEST_Y;
				locZ = QUEEN_NEST_Z;
			}
			
			final GrandBoss queen = (GrandBoss) addSpawn(QUEEN_ANT_ID, locX, locY, locZ, heading, false, 0);
			queen.setCurrentHpMp(storedHp, storedMp);
			spawnBoss(queen);
		}
	}
	
	/**
	 * Handles specific events for the Queen Ant boss logic.<br>
	 * This method processes healing actions, social behaviors, and distance checks.
	 * @param event The name of the timer to trigger.
	 * @param npc The {@code Npc} instance involved in the timer.
	 * @param player The {@code Player} instance involved in the timer.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case EVENT_HEAL:
			{
				final boolean larvaNeedsHeal = (_larvaInstance != null) && (_larvaInstance.getCurrentHp() < _larvaInstance.getMaxHp());
				final boolean queenNeedsHeal = (_queenInstance != null) && (_queenInstance.getCurrentHp() < _queenInstance.getMaxHp());
				
				for (Monster nurse : _activeNurses)
				{
					if ((nurse == null) || nurse.isDead() || nurse.isCastingNow())
					{
						continue;
					}
					
					final boolean nurseNotCasting = nurse.getAI().getIntention() != Intention.CAST;
					final WorldObject nurseTarget = nurse.getTarget();
					
					// The queen comes first, her nurses only tend the larva when she is at full health.
					if (queenNeedsHeal && (nurse.getLeader() != _larvaInstance))
					{
						if ((_queenInstance != null) && ((nurseTarget != _queenInstance) || nurseNotCasting))
						{
							nurse.setTarget(_queenInstance);
							
							final Skill healSkill = NURSE_HEAL_SKILL_ONE.getSkill();
							if (healSkill != null)
							{
								nurse.useMagic(healSkill);
							}
						}
						continue;
					}
					
					if (larvaNeedsHeal)
					{
						if ((nurseTarget != _larvaInstance) || nurseNotCasting)
						{
							nurse.setTarget(_larvaInstance);
							
							final Skill healSkill = getRandomBoolean() ? NURSE_HEAL_SKILL_ONE.getSkill() : NURSE_HEAL_SKILL_TWO.getSkill();
							if (healSkill != null)
							{
								nurse.useMagic(healSkill);
							}
						}
						continue;
					}
					
					if (nurseNotCasting && (nurseTarget != null))
					{
						nurse.setTarget(null);
					}
				}
				break;
			}
			case EVENT_ACTION:
			{
				if ((npc != null) && (getRandom(3) == 0))
				{
					if (getRandom(2) == 0)
					{
						npc.broadcastSocialAction(3);
					}
					else
					{
						npc.broadcastSocialAction(4);
					}
				}
				break;
			}
			case EVENT_QUEEN_UNLOCK:
			{
				final GrandBoss queen = (GrandBoss) addSpawn(QUEEN_ANT_ID, QUEEN_NEST_X, QUEEN_NEST_Y, QUEEN_NEST_Z, 0, false, 0);
				GrandBossManager.getInstance().setStatus(QUEEN_ANT_ID, STATUS_ALIVE);
				spawnBoss(queen);
				break;
			}
			case EVENT_DISTANCE_CHECK:
			{
				if ((_queenInstance == null) || _queenInstance.isDead())
				{
					cancelScriptTimers(EVENT_DISTANCE_CHECK);
				}
				else if ((_queenNestZone != null) && !_queenNestZone.isInsideZone(_queenInstance))
				{
					_queenInstance.clearAggroList();
					_queenInstance.getAI().setIntentionMoveTo(new Location(QUEEN_NEST_X, QUEEN_NEST_Y, QUEEN_NEST_Z));
				}
				break;
			}
			case EVENT_GUARD_CHECK:
			{
				if ((npc == null) || npc.isDead())
				{
					cancelScriptTimer(EVENT_GUARD_CHECK, npc);
				}
				else if ((_queenNestZone != null) && !_queenNestZone.isInsideZone(npc) && (npc.getSpawn() != null))
				{
					// A Guard Ant that left the nest returns to its spawn point and forgets its targets.
					npc.asMonster().clearAggroList();
					npc.teleToLocation(npc.getSpawn(), false);
				}
				break;
			}
		}
	}
	
	/**
	 * Initializes and spawns a new {@code GrandBoss} instance.<br>
	 * This method registers the boss with the manager and sets up initial script timers.<br>
	 * It also handles player teleportation logic and spawns the initial larva.
	 * @param boss The {@code GrandBoss} entity to be spawned.
	 */
	private void spawnBoss(GrandBoss boss)
	{
		GrandBossManager.getInstance().addBoss(boss);
		
		if (_queenNestZone != null)
		{
			final int initialRoll = getRandom(100);
			if (initialRoll < 33)
			{
				_queenNestZone.movePlayersTo(TELEPORT_LOCATION_ONE);
			}
			else if (getRandom(100) < 50)
			{
				_queenNestZone.movePlayersTo(TELEPORT_LOCATION_TWO);
			}
			else
			{
				_queenNestZone.movePlayersTo(TELEPORT_LOCATION_THREE);
			}
		}
		
		GrandBossManager.getInstance().addBoss(boss);
		
		startScriptTimer(EVENT_ACTION, ACTION_INTERVAL_MILLIS, boss, true);
		startScriptTimer(EVENT_HEAL, HEAL_INTERVAL_MILLIS, true);
		
		boss.broadcastPacket(new PlaySound(1, SOUND_SPAWN, 1, boss.getObjectId(), boss.getX(), boss.getY(), boss.getZ()));
		
		_queenInstance = boss;
		_larvaInstance = addSpawn(LARVA_ID, LARVA_SPAWN_X, LARVA_SPAWN_Y, LARVA_SPAWN_Z, getRandom(360), false, 0).asMonster();
	}
	
	/**
	 * Handles the initial setup for an {@code Npc} when it enters the world.<br>
	 * This method configures specific behaviors based on the NPC's unique ID.<br>
	 * It sets properties like immobilization, undying status, and raid minion flags.<br>
	 * It also triggers minion spawning or timer initialization for specific boss types.
	 * @param npc The {@code Npc} instance that was just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		final Monster monster = npc.asMonster();
		
		switch (npc.getId())
		{
			case LARVA_ID:
			{
				monster.setImmobilized(true);
				monster.setUndying(true);
				monster.setIsRaidMinion(true);
				break;
			}
			case NURSE_ID:
			{
				monster.disableCoreAI(true);
				monster.setIsRaidMinion(true);
				_activeNurses.add(monster);
				break;
			}
			case ROYAL_ID:
			{
				monster.setIsRaidMinion(true);
				break;
			}
			case GUARD_ID:
			{
				monster.setIsRaidMinion(true);
				startScriptTimer(EVENT_GUARD_CHECK, GUARD_CHECK_INTERVAL_MILLIS, npc, true);
				break;
			}
			case QUEEN_ANT_ID:
			{
				startScriptTimer(EVENT_DISTANCE_CHECK, DISTANCE_CHECK_INTERVAL_MILLIS, npc, true);
				break;
			}
		}
	}
	
	/**
	 * Handles logic when an {@code Npc} receives a faction call.<br>
	 * This method checks if the caller needs healing and triggers a skill if applicable.
	 * @param npc The {@code Npc} receiving the call.
	 * @param caller The {@code Npc} making the call.
	 * @param attacker The {@code Player} who initiated the attack.
	 * @param isSummon A boolean indicating if the action was a summon.
	 */
	@Override
	public void onFactionCall(Npc npc, Npc caller, Player attacker, boolean isSummon)
	{
		if ((caller == null) || (npc == null))
		{
			return;
		}
		
		// Nurses only tend the queen and her larva.
		final int callerId = caller.getId();
		if ((callerId != QUEEN_ANT_ID) && (callerId != LARVA_ID))
		{
			return;
		}
		
		if (!npc.isCastingNow() && (npc.getAI().getIntention() != Intention.CAST) && (caller.getCurrentHp() < caller.getMaxHp()))
		{
			npc.setTarget(caller);
			
			final Skill healSkill = NURSE_HEAL_SKILL_ONE.getSkill();
			if (healSkill != null)
			{
				npc.asAttackable().useMagic(healSkill);
			}
		}
	}
	
	/**
	 * Handles logic when an entity enters the {@code Npc} aggro range.<br>
	 * This method checks if a raid curse should be applied based on level differences.<br>
	 * It also handles specific logic for mages and summoned pets.
	 * @param npc The {@code Npc} that is being attacked.
	 * @param player The {@code Player} who triggered the aggro.
	 * @param isSummon A boolean indicating if the attacker is a summon.
	 */
	@Override
	public void onAggroRangeEnter(Npc npc, Player player, boolean isSummon)
	{
		if (npc == null)
		{
			return;
		}
		
		if (player.isGM() && player.isInvisible())
		{
			return;
		}
		
		boolean attackerIsMage;
		Playable attackerCharacter;
		
		if (isSummon)
		{
			attackerIsMage = false;
			attackerCharacter = player.getSummon();
		}
		else
		{
			attackerIsMage = player.isMageClass();
			attackerCharacter = player;
		}
		
		if (attackerCharacter == null)
		{
			return;
		}
		
		if (!NpcConfig.RAID_DISABLE_CURSE && ((attackerCharacter.getLevel() - npc.getLevel()) > RAID_CURSE_LEVEL_DIFFERENCE))
		{
			Skill curse = null;
			
			if (attackerIsMage)
			{
				if (!attackerCharacter.isMuted() && (getRandom(4) == 0))
				{
					curse = CommonSkill.RAID_CURSE.getSkill();
				}
			}
			else if (!attackerCharacter.isParalyzed() && (getRandom(4) == 0))
			{
				curse = CommonSkill.RAID_CURSE2.getSkill();
			}
			
			if (curse != null)
			{
				npc.broadcastPacket(new MagicSkillUse(npc, attackerCharacter, curse.getId(), curse.getLevel(), RAID_CURSE_CAST_TIME_MILLIS, 0));
				curse.applyEffects(npc, attackerCharacter);
			}
			
			npc.asAttackable().stopHating(attackerCharacter);
		}
	}
	
	/**
	 * Handles the logic when an {@code Npc} is killed.<br>
	 * This method manages respawn timers and cleans up active instances for specific boss entities.<br>
	 * It also handles minion death logic for royal and nurse types.
	 * @param npc The {@code Npc} that was killed.
	 * @param killer The {@code Player} who performed the kill.
	 * @param isSummon A boolean indicating if the kill was a summon.
	 */
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		final int npcId = npc.getId();
		if (npcId == QUEEN_ANT_ID)
		{
			npc.broadcastPacket(new PlaySound(1, SOUND_DEATH, 1, npc.getObjectId(), npc.getX(), npc.getY(), npc.getZ()));
			GrandBossManager.getInstance().setStatus(QUEEN_ANT_ID, STATUS_DEAD);
			
			final long baseIntervalMillis = GrandBossConfig.QUEEN_ANT_SPAWN_INTERVAL * MILLIS_PER_HOUR;
			final long randomRangeMillis = GrandBossConfig.QUEEN_ANT_SPAWN_RANDOM * MILLIS_PER_HOUR;
			final long respawnDelay = baseIntervalMillis + getRandom(-randomRangeMillis, randomRangeMillis);
			
			final long nextRespawnTime = System.currentTimeMillis() + respawnDelay;
			LOGGER.info("Queen Ant will respawn at: " + TimeUtil.getDateTimeString(nextRespawnTime));
			
			startScriptTimer(EVENT_QUEEN_UNLOCK, respawnDelay);
			cancelScriptTimer(EVENT_ACTION, npc);
			cancelScriptTimer(EVENT_HEAL);
			
			final StatSet bossInfo = GrandBossManager.getInstance().getStatSet(QUEEN_ANT_ID);
			bossInfo.set(VAR_RESPAWN_TIME, nextRespawnTime);
			GrandBossManager.getInstance().setStatSet(QUEEN_ANT_ID, bossInfo);
			
			_activeNurses.clear();
			
			if (_larvaInstance != null)
			{
				_larvaInstance.deleteMe();
			}
			
			_larvaInstance = null;
			_queenInstance = null;
			
			cancelScriptTimers(EVENT_DISTANCE_CHECK);
		}
		else if ((_queenInstance != null) && !_queenInstance.isAlikeDead())
		{
			if (npcId == ROYAL_ID)
			{
				final Monster royal = npc.asMonster();
				final Monster leader = royal.getLeader();
				if (leader != null)
				{
					int respawnDelay = ROYAL_RESPAWN_SECONDS * 1000;
					leader.getMinionList().onMinionDie(royal, respawnDelay);
				}
			}
			else if (npcId == NURSE_ID)
			{
				final Monster nurse = npc.asMonster();
				_activeNurses.remove(nurse);
				
				final Monster leader = nurse.getLeader();
				if (leader != null)
				{
					leader.getMinionList().onMinionDie(nurse, NURSE_RESPAWN_DELAY_MILLIS);
				}
			}
		}
	}
	
	/**
	 * This is the entry point for the {@code QueenAnt} class.<br>
	 * It initializes a new instance of the boss AI handler.
	 * @param args The command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new QueenAnt();
	}
}
