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
package ai.bosses.Antharas;

import org.l2jmobius.commons.time.TimeUtil;
import org.l2jmobius.gameserver.config.GrandBossConfig;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Attackable;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.enums.player.MountType;
import org.l2jmobius.gameserver.entity.actor.instance.GrandBoss;
import org.l2jmobius.gameserver.entity.zone.type.NoRestartZone;
import org.l2jmobius.gameserver.managers.GrandBossManager;
import org.l2jmobius.gameserver.managers.ZoneManager;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.SkillCaster;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;
import org.l2jmobius.gameserver.network.serverpackets.Earthquake;
import org.l2jmobius.gameserver.network.serverpackets.ExShowScreenMessage;
import org.l2jmobius.gameserver.network.serverpackets.PlaySound;
import org.l2jmobius.gameserver.network.serverpackets.SocialAction;
import org.l2jmobius.gameserver.network.serverpackets.SpecialCamera;
import org.l2jmobius.gameserver.util.MathUtil;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class manages the AI behavior for the boss {@code Antharas}.<br>
 * It handles state transitions, cinematic sequences, and minion management.<br>
 * The script also controls advanced skill rotations and scripted movement phases.
 * @author BazookaRpm
 */
public class Antharas extends Script
{
	// NPC IDs.
	private static final int ANTHARAS_NPC_ID = 29019; // Antharas.
	private static final int ANTHARAS_BEHEMOTH_ID = 29069; // Behemoth Dragon.
	private static final int ANTHARAS_HEART_ID = 13001; // Heart of Warding.
	private static final int ANTHARAS_TELEPORT_CUBE_ID = 31859; // Teleportation Cubic.
	
	// Item IDs.
	private static final int ANTHARAS_STONE_ITEM_ID = 3865; // Portal Stone.
	
	// Antharas skills.
	private static final SkillHolder ANTHARAS_JUMP = new SkillHolder(4106, 1); // Antharas Stun.
	private static final SkillHolder ANTHARAS_TAIL_ATTACK = new SkillHolder(4107, 1); // Antharas Stun (tail).
	private static final SkillHolder ANTHARAS_FEAR = new SkillHolder(4108, 1); // Antharas Terror.
	private static final SkillHolder ANTHARAS_DEBUFF = new SkillHolder(4109, 1); // Curse of Antharas.
	private static final SkillHolder ANTHARAS_MOUTH_ATTACK = new SkillHolder(4110, 2); // Breath Attack.
	private static final SkillHolder ANTHARAS_BREATH_ATTACK = new SkillHolder(4111, 1); // Antharas Fossilization.
	private static final SkillHolder ANTHARAS_NORMAL_ATTACK = new SkillHolder(4112, 1); // Ordinary Attack.
	private static final SkillHolder ANTHARAS_NORMAL_ATTACK_EX = new SkillHolder(4113, 1); // Ordinary Attack (extra).
	private static final SkillHolder ANTHARAS_REGEN_PHASE_1 = new SkillHolder(4125, 1); // Antharas Regeneration.
	private static final SkillHolder ANTHARAS_REGEN_PHASE_2 = new SkillHolder(4239, 1); // Antharas Regeneration.
	private static final SkillHolder ANTHARAS_REGEN_PHASE_3 = new SkillHolder(4240, 1); // Antharas Regeneration.
	private static final SkillHolder ANTHARAS_REGEN_PHASE_4 = new SkillHolder(4241, 1); // Antharas Regeneration.
	private static final SkillHolder ANTHARAS_ANTI_STRIDER = new SkillHolder(4258, 1); // Hinder Strider.
	private static final SkillHolder ANTHARAS_FEAR_SHORT = new SkillHolder(5092, 1); // Antharas Terror (short).
	private static final SkillHolder ANTHARAS_METEOR = new SkillHolder(5093, 1); // Antharas Meteor.
	
	// Zone.
	private static final NoRestartZone ANTHARAS_NEST_ZONE = ZoneManager.getInstance().getZoneById(70050, NoRestartZone.class); // Antharas Nest zone.
	
	// Grand boss status.
	private static final int STATUS_ALIVE = 0;
	private static final int STATUS_WAITING = 1;
	private static final int STATUS_IN_FIGHT = 2;
	private static final int STATUS_DEAD = 3;
	
	// Event names.
	private static final String EVENT_ENTER = "ENTER";
	private static final String EVENT_EXIT = "EXIT";
	private static final String EVENT_SPAWN_ANTHARAS = "SPAWN_ANTHARAS";
	private static final String EVENT_CAMERA_1 = "CAMERA_1";
	private static final String EVENT_CAMERA_2 = "CAMERA_2";
	private static final String EVENT_CAMERA_3 = "CAMERA_3";
	private static final String EVENT_CAMERA_4 = "CAMERA_4";
	private static final String EVENT_CAMERA_5 = "CAMERA_5";
	private static final String EVENT_SOCIAL = "SOCIAL";
	private static final String EVENT_START_MOVE = "START_MOVE";
	private static final String EVENT_SET_REGEN = "SET_REGEN";
	private static final String EVENT_CHECK_ATTACK = "CHECK_ATTACK";
	private static final String EVENT_SPAWN_MINION = "SPAWN_MINION";
	private static final String EVENT_CLEAR_ZONE = "CLEAR_ZONE";
	private static final String EVENT_CLEAR_STATUS = "CLEAR_STATUS";
	private static final String EVENT_SKIP_WAITING = "SKIP_WAITING";
	private static final String EVENT_RESPAWN_ANTHARAS = "RESPAWN_ANTHARAS";
	private static final String EVENT_DESPAWN_MINIONS = "DESPAWN_MINIONS";
	private static final String EVENT_ABORT_FIGHT = "ABORT_FIGHT";
	private static final String EVENT_MANAGE_SKILL = "MANAGE_SKILL";
	
	// Teleport and position constants.
	private static final Location ANTHARAS_IDLE_LOCATION = new Location(185708, 114298, -8221);
	private static final Location ANTHARAS_SPAWN_LOCATION = new Location(181323, 114850, -7623, 32542);
	private static final Location ANTHARAS_MOVE_TARGET_LOCATION = new Location(179011, 114871, -7704);
	private static final int TELEPORT_EXIT_BASE_X = 79800;
	private static final int TELEPORT_EXIT_BASE_Y = 151200;
	private static final int TELEPORT_EXIT_Z = -3534;
	
	// Timing constants (milliseconds).
	private static final long CHECK_ATTACK_INTERVAL = 60000L;
	private static final long MINION_SPAWN_INTERVAL = 60000L;
	private static final long BEHEMOTH_LOCKOUT = 5400000L;
	private static final long REGEN_INTERVAL = 60000L;
	private static final long INACTIVITY_LIMIT = 900000L;
	private static final long TELEPORT_CUBE_DURATION = 900000L;
	
	// Distance / range constants.
	private static final int MAX_THREAT_DISTANCE = 9000;
	
	// Misc.
	private GrandBoss _antharasBoss = null;
	private static long _lastAttackTime = 0;
	private static long _nextBehemothTime = 0;
	private static Player _primaryAttacker = null;
	private static Player _secondaryAttacker = null;
	private static Player _tertiaryAttacker = null;
	private static int _primaryAttackerHate = 0;
	private static int _secondaryAttackerHate = 0;
	private static int _tertiaryAttackerHate = 0;
	
	/**
	 * Initializes the {@code Antharas} boss logic.<br>
	 * Registers all necessary NPC IDs and event handlers.<br>
	 * Sets up the initial state of the boss based on its current status.
	 */
	private Antharas()
	{
		addStartNpc(ANTHARAS_HEART_ID, ANTHARAS_TELEPORT_CUBE_ID);
		addTalkId(ANTHARAS_HEART_ID, ANTHARAS_TELEPORT_CUBE_ID);
		addFirstTalkId(ANTHARAS_HEART_ID);
		addSpawnId(ANTHARAS_NPC_ID);
		addSpellFinishedId(ANTHARAS_NPC_ID);
		addAttackId(ANTHARAS_NPC_ID, ANTHARAS_BEHEMOTH_ID);
		addKillId(ANTHARAS_NPC_ID);
		
		final StatSet antharasInfo = GrandBossManager.getInstance().getStatSet(ANTHARAS_NPC_ID);
		final double currentHp = antharasInfo.getDouble("currentHP");
		final double currentMp = antharasInfo.getDouble("currentMP");
		final int savedX = antharasInfo.getInt("loc_x");
		final int savedY = antharasInfo.getInt("loc_y");
		final int savedZ = antharasInfo.getInt("loc_z");
		final int savedHeading = antharasInfo.getInt("heading");
		final long respawnTime = antharasInfo.getLong("respawn_time");
		
		switch (getStatus())
		{
			case STATUS_ALIVE:
			{
				resetFightState();
				_antharasBoss = (GrandBoss) addSpawn(ANTHARAS_NPC_ID, ANTHARAS_IDLE_LOCATION, false, 0);
				_antharasBoss.setCurrentHpMp(currentHp, currentMp);
				addBoss(_antharasBoss);
				break;
			}
			case STATUS_WAITING:
			{
				resetFightState();
				_antharasBoss = (GrandBoss) addSpawn(ANTHARAS_NPC_ID, ANTHARAS_IDLE_LOCATION, false, 0);
				_antharasBoss.setCurrentHpMp(currentHp, currentMp);
				addBoss(_antharasBoss);
				startScriptTimer(EVENT_SPAWN_ANTHARAS, GrandBossConfig.ANTHARAS_WAIT_TIME * 60000L);
				break;
			}
			case STATUS_IN_FIGHT:
			{
				ANTHARAS_NEST_ZONE.setEscapeLocked(true);
				_antharasBoss = (GrandBoss) addSpawn(ANTHARAS_NPC_ID, savedX, savedY, savedZ, savedHeading, false, 0);
				_antharasBoss.setCurrentHpMp(currentHp, currentMp);
				addBoss(_antharasBoss);
				_lastAttackTime = System.currentTimeMillis();
				startScriptTimer(EVENT_CHECK_ATTACK, CHECK_ATTACK_INTERVAL, _antharasBoss);
				startScriptTimer(EVENT_SPAWN_MINION, MINION_SPAWN_INTERVAL, _antharasBoss);
				break;
			}
			case STATUS_DEAD:
			{
				final long remainingTime = respawnTime - System.currentTimeMillis();
				if (remainingTime > 0)
				{
					startScriptTimer(EVENT_CLEAR_STATUS, remainingTime);
				}
				else
				{
					setStatus(STATUS_ALIVE);
					resetFightState();
					_antharasBoss = (GrandBoss) addSpawn(ANTHARAS_NPC_ID, ANTHARAS_IDLE_LOCATION, false, 0);
					addBoss(_antharasBoss);
				}
				break;
			}
		}
	}
	
	/**
	 * Handles various game events for the Antharas boss encounter.<br>
	 * This method processes logic such as entering/exiting the nest, camera sequences, and combat mechanics.<br>
	 * It manages player teleportation, quest timers, and NPC behaviors based on the provided event type.
	 * @param event The name of the event to be processed.
	 * @param npc The {@code Npc} instance associated with the boss or encounter.
	 * @param player The {@code Player} who triggered the event.
	 * @return A {@code String} representing the HTML text for UI display, or {@code null}.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case EVENT_ENTER:
			{
				String htmlText = null;
				final int status = getStatus();
				if (status == STATUS_DEAD)
				{
					htmlText = "13001-01.html";
				}
				else if (status == STATUS_IN_FIGHT)
				{
					htmlText = "13001-02.html";
				}
				else if (!hasQuestItems(player, ANTHARAS_STONE_ITEM_ID))
				{
					htmlText = "13001-03.html";
				}
				else if (hasQuestItems(player, ANTHARAS_STONE_ITEM_ID))
				{
					takeItems(player, ANTHARAS_STONE_ITEM_ID, 1);
					player.teleToLocation(179700 + getRandom(700), 113800 + getRandom(2100), -7709);
					if (status != STATUS_WAITING)
					{
						setStatus(STATUS_WAITING);
						startScriptTimer(EVENT_SPAWN_ANTHARAS, GrandBossConfig.ANTHARAS_WAIT_TIME * 60000L);
					}
				}
				
				return htmlText;
			}
			case EVENT_EXIT:
			{
				player.teleToLocation(TELEPORT_EXIT_BASE_X + getRandom(600), TELEPORT_EXIT_BASE_Y + getRandom(1100), TELEPORT_EXIT_Z);
				break;
			}
			case EVENT_SPAWN_ANTHARAS:
			{
				spawnAntharas();
				break;
			}
			case EVENT_CLEAR_STATUS:
			{
				clearStatus();
				break;
			}
			case EVENT_SKIP_WAITING:
			{
				if (getStatus() == STATUS_WAITING)
				{
					cancelScriptTimer(EVENT_SPAWN_ANTHARAS);
					notifyEvent(EVENT_SPAWN_ANTHARAS, null, null);
					if (player != null)
					{
						player.sendMessage(getClass().getSimpleName() + ": Skipping waiting time ...");
					}
				}
				else if (player != null)
				{
					player.sendMessage(getClass().getSimpleName() + ": You can't skip waiting time right now!");
				}
				break;
			}
			case EVENT_RESPAWN_ANTHARAS:
			{
				if (getStatus() == STATUS_DEAD)
				{
					setRespawn(0);
					cancelScriptTimer(EVENT_CLEAR_STATUS);
					notifyEvent(EVENT_CLEAR_STATUS, null, null);
					if (player != null)
					{
						player.sendMessage(getClass().getSimpleName() + ": Antharas has been respawned.");
					}
				}
				else if (player != null)
				{
					player.sendMessage(getClass().getSimpleName() + ": You can't respawn antharas while antharas is alive!");
				}
				break;
			}
			case EVENT_DESPAWN_MINIONS:
			{
				if (getStatus() == STATUS_IN_FIGHT)
				{
					for (Creature creature : ANTHARAS_NEST_ZONE.getCharactersInside())
					{
						if ((creature != null) && creature.isNpc() && (creature.getId() == ANTHARAS_BEHEMOTH_ID))
						{
							creature.deleteMe();
						}
					}
					
					if (player != null)
					{
						player.sendMessage(getClass().getSimpleName() + ": All minions have been deleted!");
					}
				}
				else if (player != null)
				{
					player.sendMessage(getClass().getSimpleName() + ": You can't despawn minions right now!");
				}
				break;
			}
			case EVENT_ABORT_FIGHT:
			{
				if (getStatus() == STATUS_IN_FIGHT)
				{
					setStatus(STATUS_ALIVE);
					cancelScriptTimer(EVENT_CHECK_ATTACK, _antharasBoss);
					cancelScriptTimer(EVENT_SPAWN_MINION, _antharasBoss);
					cancelScriptTimer(EVENT_SET_REGEN, _antharasBoss);
					
					for (Creature creature : ANTHARAS_NEST_ZONE.getCharactersInside())
					{
						if (creature == null)
						{
							continue;
						}
						
						if (creature.isNpc())
						{
							if (creature.getId() == ANTHARAS_NPC_ID)
							{
								creature.teleToLocation(ANTHARAS_IDLE_LOCATION);
							}
							else
							{
								creature.deleteMe();
							}
						}
						else if (creature.isPlayer() && !creature.isGM())
						{
							creature.teleToLocation(TELEPORT_EXIT_BASE_X + getRandom(600), TELEPORT_EXIT_BASE_Y + getRandom(1100), TELEPORT_EXIT_Z);
						}
					}
					
					resetFightState();
					if (player != null)
					{
						player.sendMessage(getClass().getSimpleName() + ": Fight has been aborted!");
					}
				}
				else if (player != null)
				{
					player.sendMessage(getClass().getSimpleName() + ": You can't abort fight right now!");
				}
				break;
			}
		}
		
		return null;
	}
	
	/**
	 * Handles the timers of the Antharas boss encounter.<br>
	 * It processes the fight start, the camera sequence, the regeneration and attack checks, the Behemoth spawns and the clear zone.
	 * @param event The name of the timer to be processed.
	 * @param npc The {@code Npc} instance associated with the timer.
	 * @param player The {@code Player} who triggered the timer.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case EVENT_SPAWN_ANTHARAS:
			{
				spawnAntharas();
				break;
			}
			case EVENT_CAMERA_1:
			{
				if (npc == null)
				{
					break;
				}
				
				ANTHARAS_NEST_ZONE.broadcastPacket(new SpecialCamera(npc, 700, 13, -19, 0, 10000, 20000, 0, 0, 0, 0, 0));
				startScriptTimer(EVENT_CAMERA_2, 3000, npc);
				break;
			}
			case EVENT_CAMERA_2:
			{
				if (npc == null)
				{
					break;
				}
				
				ANTHARAS_NEST_ZONE.broadcastPacket(new SpecialCamera(npc, 700, 13, 0, 6000, 10000, 20000, 0, 0, 0, 0, 0));
				startScriptTimer(EVENT_CAMERA_3, 10000, npc);
				break;
			}
			case EVENT_CAMERA_3:
			{
				if (npc == null)
				{
					break;
				}
				
				ANTHARAS_NEST_ZONE.broadcastPacket(new SpecialCamera(npc, 3700, 0, -3, 0, 10000, 10000, 0, 0, 0, 0, 0));
				ANTHARAS_NEST_ZONE.broadcastPacket(new SocialAction(npc.getObjectId(), 1));
				startScriptTimer(EVENT_CAMERA_4, 200, npc);
				startScriptTimer(EVENT_SOCIAL, 5200, npc);
				break;
			}
			case EVENT_CAMERA_4:
			{
				if (npc == null)
				{
					break;
				}
				
				ANTHARAS_NEST_ZONE.broadcastPacket(new SpecialCamera(npc, 1100, 0, -3, 22000, 10000, 30000, 0, 0, 0, 0, 0));
				startScriptTimer(EVENT_CAMERA_5, 10800, npc);
				break;
			}
			case EVENT_CAMERA_5:
			{
				if (npc == null)
				{
					break;
				}
				
				ANTHARAS_NEST_ZONE.broadcastPacket(new SpecialCamera(npc, 1100, 0, -3, 300, 10000, 7000, 0, 0, 0, 0, 0));
				startScriptTimer(EVENT_START_MOVE, 1900, npc);
				break;
			}
			case EVENT_SOCIAL:
			{
				if (npc == null)
				{
					break;
				}
				
				ANTHARAS_NEST_ZONE.broadcastPacket(new SocialAction(npc.getObjectId(), 2));
				break;
			}
			case EVENT_START_MOVE:
			{
				if (npc == null)
				{
					break;
				}
				
				npc.disableCoreAI(false);
				npc.setRandomWalking(true);
				
				World.forFirstVisibleObjectInRange(npc, Player.class, 4000, nearbyPlayer -> nearbyPlayer.isHero() && GrandBossConfig.ANTHARAS_RECOGNIZE_HERO, nearbyPlayer ->
				{
					ANTHARAS_NEST_ZONE.broadcastPacket(new ExShowScreenMessage(nearbyPlayer.getName() + "!!!! You cannot hope to defeat me with your meager strength.", 2, 4000));
				});
				
				npc.getAI().setIntentionMoveTo(ANTHARAS_MOVE_TARGET_LOCATION);
				startScriptTimer(EVENT_CHECK_ATTACK, CHECK_ATTACK_INTERVAL, npc);
				startScriptTimer(EVENT_SPAWN_MINION, MINION_SPAWN_INTERVAL, npc);
				break;
			}
			case EVENT_SET_REGEN:
			{
				if (npc == null)
				{
					break;
				}
				
				if (npc.getCurrentHp() < (npc.getMaxHp() * 0.25))
				{
					if (!npc.isAffectedBySkill(ANTHARAS_REGEN_PHASE_4.getSkillId()))
					{
						npc.getAI().setIntentionCast(ANTHARAS_REGEN_PHASE_4.getSkill(), npc);
					}
				}
				else if (npc.getCurrentHp() < (npc.getMaxHp() * 0.5))
				{
					if (!npc.isAffectedBySkill(ANTHARAS_REGEN_PHASE_3.getSkillId()))
					{
						npc.getAI().setIntentionCast(ANTHARAS_REGEN_PHASE_3.getSkill(), npc);
					}
				}
				else if (npc.getCurrentHp() < (npc.getMaxHp() * 0.75))
				{
					if (!npc.isAffectedBySkill(ANTHARAS_REGEN_PHASE_2.getSkillId()))
					{
						npc.getAI().setIntentionCast(ANTHARAS_REGEN_PHASE_2.getSkill(), npc);
					}
				}
				else if (!npc.isAffectedBySkill(ANTHARAS_REGEN_PHASE_1.getSkillId()))
				{
					npc.getAI().setIntentionCast(ANTHARAS_REGEN_PHASE_1.getSkill(), npc);
				}
				
				startScriptTimer(EVENT_SET_REGEN, REGEN_INTERVAL, npc);
				break;
			}
			case EVENT_CHECK_ATTACK:
			{
				if (npc == null)
				{
					break;
				}
				
				if ((_lastAttackTime + INACTIVITY_LIMIT) < System.currentTimeMillis())
				{
					setStatus(STATUS_ALIVE);
					for (Creature creature : ANTHARAS_NEST_ZONE.getCharactersInside())
					{
						if (creature == null)
						{
							continue;
						}
						
						if (creature.isNpc())
						{
							if (creature.getId() == ANTHARAS_NPC_ID)
							{
								creature.teleToLocation(ANTHARAS_IDLE_LOCATION);
							}
							else
							{
								creature.deleteMe();
							}
						}
						else if (creature.isPlayer())
						{
							creature.teleToLocation(TELEPORT_EXIT_BASE_X + getRandom(600), TELEPORT_EXIT_BASE_Y + getRandom(1100), TELEPORT_EXIT_Z);
						}
					}
					
					resetFightState();
					cancelScriptTimer(EVENT_CHECK_ATTACK, npc);
					cancelScriptTimer(EVENT_SPAWN_MINION, npc);
					cancelScriptTimer(EVENT_SET_REGEN, npc);
				}
				else
				{
					if (_primaryAttackerHate > 10)
					{
						_primaryAttackerHate -= getRandom(10);
					}
					
					if (_secondaryAttackerHate > 10)
					{
						_secondaryAttackerHate -= getRandom(10);
					}
					
					if (_tertiaryAttackerHate > 10)
					{
						_tertiaryAttackerHate -= getRandom(10);
					}
					
					manageSkills(npc);
					startScriptTimer(EVENT_CHECK_ATTACK, CHECK_ATTACK_INTERVAL, npc);
				}
				break;
			}
			case EVENT_SPAWN_MINION:
			{
				if (npc == null)
				{
					break;
				}
				
				// Below half HP one Behemoth Dragon joins the fight, the next one waits 90 minutes.
				if ((npc.getCurrentHp() < (npc.getMaxHp() / 2)) && (System.currentTimeMillis() >= _nextBehemothTime))
				{
					addSpawn(ANTHARAS_BEHEMOTH_ID, npc, true);
					_nextBehemothTime = System.currentTimeMillis() + BEHEMOTH_LOCKOUT;
				}
				
				startScriptTimer(EVENT_SPAWN_MINION, MINION_SPAWN_INTERVAL, npc);
				break;
			}
			case EVENT_CLEAR_ZONE:
			{
				for (Creature creature : ANTHARAS_NEST_ZONE.getCharactersInside())
				{
					if (creature == null)
					{
						continue;
					}
					
					if (creature.isNpc())
					{
						creature.deleteMe();
					}
					else if (creature.isPlayer())
					{
						creature.teleToLocation(TELEPORT_EXIT_BASE_X + getRandom(600), TELEPORT_EXIT_BASE_Y + getRandom(1100), TELEPORT_EXIT_Z);
					}
				}
				break;
			}
			case EVENT_CLEAR_STATUS:
			{
				clearStatus();
				break;
			}
			case EVENT_MANAGE_SKILL:
			{
				if (npc != null)
				{
					manageSkills(npc);
				}
				break;
			}
		}
	}
	
	/**
	 * Spawns Antharas at the nest entrance and starts the camera sequence.
	 */
	private void spawnAntharas()
	{
		if (_antharasBoss == null)
		{
			return;
		}
		
		_antharasBoss.disableCoreAI(true);
		_antharasBoss.setRandomWalking(false);
		_antharasBoss.teleToLocation(ANTHARAS_SPAWN_LOCATION);
		setStatus(STATUS_IN_FIGHT);
		_lastAttackTime = System.currentTimeMillis();
		ANTHARAS_NEST_ZONE.broadcastPacket(new PlaySound("BS02_A"));
		startScriptTimer(EVENT_CAMERA_1, 23, _antharasBoss);
	}
	
	/**
	 * Respawns Antharas at the idle location and resets the fight state.
	 */
	private void clearStatus()
	{
		_antharasBoss = (GrandBoss) addSpawn(ANTHARAS_NPC_ID, ANTHARAS_IDLE_LOCATION, false, 0);
		addBoss(_antharasBoss);
		World.broadcastToAllOnlinePlayers(new Earthquake(ANTHARAS_IDLE_LOCATION.getX(), ANTHARAS_IDLE_LOCATION.getY(), ANTHARAS_IDLE_LOCATION.getZ(), 20, 10));
		setStatus(STATUS_ALIVE);
		resetFightState();
	}
	
	/**
	 * Handles the logic when an {@code Npc} is attacked by a {@code Player}.<br>
	 * This method updates AI parameters based on health and checks for specific conditions.<br>
	 * @param npc The {@code Npc} being attacked.
	 * @param attacker The {@code Player} performing the attack.
	 * @param damage The amount of {@code int} damage dealt.
	 * @param isSummon Whether the attacker is a summon.
	 * @param skill The {@code Skill} used for the attack, or {@code null}.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon, Skill skill)
	{
		final int npcId = npc.getId();
		if (npcId == ANTHARAS_NPC_ID)
		{
			_lastAttackTime = System.currentTimeMillis();
			
			if (!ANTHARAS_NEST_ZONE.isCharacterInZone(attacker) || (getStatus() != STATUS_IN_FIGHT))
			{
				LOGGER.warning(getClass().getSimpleName() + ": Player " + attacker.getName() + " attacked Antharas in invalid conditions!");
				attacker.teleToLocation(80464, 152294, -3534);
			}
			
			if ((attacker.getMountType() == MountType.STRIDER) && !attacker.isAffectedBySkill(ANTHARAS_ANTI_STRIDER.getSkillId()) && SkillCaster.checkUseConditions(npc, ANTHARAS_ANTI_STRIDER.getSkill()))
			{
				addSkillCastDesire(npc, attacker, ANTHARAS_ANTI_STRIDER.getSkill(), 100);
			}
			
			if (skill == null)
			{
				refreshAiParams(attacker, damage * 1000);
			}
			else if (npc.getCurrentHp() < (npc.getMaxHp() * 0.25))
			{
				refreshAiParams(attacker, (damage / 3) * 100);
			}
			else if (npc.getCurrentHp() < (npc.getMaxHp() * 0.5))
			{
				refreshAiParams(attacker, damage * 20);
			}
			else if (npc.getCurrentHp() < (npc.getMaxHp() * 0.75))
			{
				refreshAiParams(attacker, damage * 10);
			}
			else
			{
				refreshAiParams(attacker, (damage / 3) * 20);
			}
			
			manageSkills(npc);
		}
	}
	
	/**
	 * This method is called when an {@code Npc} is killed.<br>
	 * It handles the death logic for Antharas and his minions.<br>
	 * If Antharas dies, it triggers respawn timers and visual effects.<br>
	 * If a minion dies inside the nest zone, it updates the minion count.
	 * @param npc The {@code Npc} that was killed.
	 * @param killer The {@code Player} who dealt the killing blow.
	 * @param isSummon Indicates if the kill was performed by a summon.
	 */
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		final int npcId = npc.getId();
		if (npcId == ANTHARAS_NPC_ID)
		{
			if ((killer == null) || !ANTHARAS_NEST_ZONE.isCharacterInZone(killer))
			{
				LOGGER.warning(getClass().getSimpleName() + ": Antharas was killed by " + ((killer != null) ? killer.getName() : "unknown") + " outside of nest zone. Forcing death handling.");
			}
			
			_antharasBoss = null;
			notifyEvent(EVENT_DESPAWN_MINIONS, null, null);
			ANTHARAS_NEST_ZONE.broadcastPacket(new SpecialCamera(npc, 1200, 20, -10, 0, 10000, 13000, 0, 0, 0, 0, 0));
			ANTHARAS_NEST_ZONE.broadcastPacket(new PlaySound("BS01_D"));
			addSpawn(ANTHARAS_TELEPORT_CUBE_ID, 177615, 114941, -7709, 0, false, TELEPORT_CUBE_DURATION);
			
			final long baseIntervalMillis = GrandBossConfig.ANTHARAS_SPAWN_INTERVAL * 3600000L;
			final long randomRangeMillis = GrandBossConfig.ANTHARAS_SPAWN_RANDOM * 3600000L;
			final long respawnDelay = baseIntervalMillis + getRandom(-randomRangeMillis, randomRangeMillis);
			
			setRespawn(respawnDelay);
			startScriptTimer(EVENT_CLEAR_STATUS, respawnDelay);
			cancelScriptTimer(EVENT_SET_REGEN, npc);
			cancelScriptTimer(EVENT_CHECK_ATTACK, npc);
			cancelScriptTimer(EVENT_SPAWN_MINION, npc);
			startScriptTimer(EVENT_CLEAR_ZONE, TELEPORT_CUBE_DURATION);
			setStatus(STATUS_DEAD);
			
			final long nextRespawnTime = System.currentTimeMillis() + respawnDelay;
			LOGGER.info("Antharas will respawn at: " + TimeUtil.getDateTimeString(nextRespawnTime));
			
			resetFightState();
		}
	}
	
	/**
	 * This method is called when an {@code Npc} spawns.<br>
	 * It initializes the boss behavior if the NPC matches the main boss ID.<br>
	 * @param npc The {@code Npc} instance that has just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		if (npc.getId() == ANTHARAS_NPC_ID)
		{
			final Attackable antharasAttackable = npc.asAttackable();
			antharasAttackable.setCanReturnToSpawnPoint(false);
			npc.setRandomWalking(false);
			
			startScriptTimer(EVENT_SET_REGEN, REGEN_INTERVAL, npc);
			antharasAttackable.setOnKillDelay(0);
		}
	}
	
	/**
	 * Handles logic that occurs after a spell is completed.<br>
	 * It schedules the next skill choice.
	 * @param npc The {@code Npc} that cast the skill.
	 * @param player The {@code Player} who was targeted by the skill.
	 * @param skill The {@code Skill} object representing the finished spell.
	 */
	@Override
	public void onSpellFinished(Npc npc, Player player, Skill skill)
	{
		startScriptTimer(EVENT_MANAGE_SKILL, 1000, npc);
	}
	
	/**
	 * Removes the boss from the game world.<br>
	 * This method deletes the {@code _antharasBoss} instance if it exists.<br>
	 * It then calls the superclass {@code unload} method.
	 * @param removeFromList Determines whether to remove this object from the internal list.
	 */
	@Override
	public void unload(boolean removeFromList)
	{
		if (_antharasBoss != null)
		{
			_antharasBoss.deleteMe();
			_antharasBoss = null;
		}
		
		super.unload(removeFromList);
	}
	
	/**
	 * Retrieves the current status of the boss.<br>
	 * This method queries the {@code GrandBossManager} for the specific NPC ID.
	 * @return The integer status value of the boss.
	 */
	private int getStatus()
	{
		return GrandBossManager.getInstance().getStatus(ANTHARAS_NPC_ID);
	}
	
	/**
	 * Registers the provided {@code GrandBoss} instance with the global manager.<br>
	 * This ensures the boss is tracked by the system.
	 * @param grandBoss The {@code GrandBoss} object to be added.
	 */
	private void addBoss(GrandBoss grandBoss)
	{
		GrandBossManager.getInstance().addBoss(grandBoss);
	}
	
	/**
	 * Updates the current status of the boss in the {@code GrandBossManager}.<br>
	 * This method synchronizes the internal state with the global manager.
	 * @param status The new status value to apply.
	 */
	private void setStatus(int status)
	{
		GrandBossManager.getInstance().setStatus(ANTHARAS_NPC_ID, status);
		ANTHARAS_NEST_ZONE.setEscapeLocked(status == STATUS_IN_FIGHT); // Nobody leaves until Antharas falls or the raid is wiped.
	}
	
	/**
	 * Sets the time when the boss will reappear.<br>
	 * This updates the {@code respawn_time} in the {@code GrandBossManager}.
	 * @param respawnTime The amount of time to wait before the next spawn.
	 */
	private void setRespawn(long respawnTime)
	{
		GrandBossManager.getInstance().getStatSet(ANTHARAS_NPC_ID).set("respawn_time", System.currentTimeMillis() + respawnTime);
	}
	
	/**
	 * Resets all internal fight variables to their default values.<br>
	 * This method clears the current combat state for the boss.<br>
	 * It resets timers, minion counts, and attacker tracking data.
	 */
	private void resetFightState()
	{
		_lastAttackTime = 0;
		_nextBehemothTime = 0;
		_primaryAttacker = null;
		_secondaryAttacker = null;
		_tertiaryAttacker = null;
		_primaryAttackerHate = 0;
		_secondaryAttackerHate = 0;
		_tertiaryAttackerHate = 0;
	}
	
	/**
	 * Updates the hate levels for the primary, secondary, and tertiary attackers.<br>
	 * This method determines which player should be targeted based on the damage dealt.<br>
	 * It assigns a new hate value if the current damage exceeds the existing threshold.
	 * @param attacker The {@code Player} who performed the attack.
	 * @param damage The amount of damage dealt by the attack.
	 */
	private void refreshAiParams(Player attacker, int damage)
	{
		if ((_primaryAttacker != null) && (attacker == _primaryAttacker))
		{
			if (_primaryAttackerHate < (damage + 1000))
			{
				_primaryAttackerHate = damage + getRandom(3000);
			}
		}
		else if ((_secondaryAttacker != null) && (attacker == _secondaryAttacker))
		{
			if (_secondaryAttackerHate < (damage + 1000))
			{
				_secondaryAttackerHate = damage + getRandom(3000);
			}
		}
		else if ((_tertiaryAttacker != null) && (attacker == _tertiaryAttacker))
		{
			if (_tertiaryAttackerHate < (damage + 1000))
			{
				_tertiaryAttackerHate = damage + getRandom(3000);
			}
		}
		else
		{
			final int minimumHate = MathUtil.min(_primaryAttackerHate, _secondaryAttackerHate, _tertiaryAttackerHate);
			if (_primaryAttackerHate == minimumHate)
			{
				_primaryAttackerHate = damage + getRandom(3000);
				_primaryAttacker = attacker;
			}
			else if (_secondaryAttackerHate == minimumHate)
			{
				_secondaryAttackerHate = damage + getRandom(3000);
				_secondaryAttacker = attacker;
			}
			else if (_tertiaryAttackerHate == minimumHate)
			{
				_tertiaryAttackerHate = damage + getRandom(3000);
				_tertiaryAttacker = attacker;
			}
		}
	}
	
	/**
	 * This method handles the logic for selecting and casting skills based on the NPC's health and target threat.<br>
	 * It identifies the most threatening attacker and chooses a skill from various options depending on current conditions.<br>
	 * The method updates the AI intention or adds a cast desire for the chosen {@code Skill}.
	 * @param npc The {@code Npc} instance whose skills are being managed.
	 */
	private void manageSkills(Npc npc)
	{
		if (npc.isCastingNow() || npc.isCoreAIDisabled() || !npc.isInCombat())
		{
			return;
		}
		
		Player selectedTarget = null;
		int selectedSlot = 0;
		int selectedHate = 0;
		
		if ((_primaryAttacker == null) || (npc.calculateDistance3D(_primaryAttacker) > MAX_THREAT_DISTANCE) || _primaryAttacker.isDead())
		{
			_primaryAttackerHate = 0;
		}
		
		if ((_secondaryAttacker == null) || (npc.calculateDistance3D(_secondaryAttacker) > MAX_THREAT_DISTANCE) || _secondaryAttacker.isDead())
		{
			_secondaryAttackerHate = 0;
		}
		
		if ((_tertiaryAttacker == null) || (npc.calculateDistance3D(_tertiaryAttacker) > MAX_THREAT_DISTANCE) || _tertiaryAttacker.isDead())
		{
			_tertiaryAttackerHate = 0;
		}
		
		if (_primaryAttackerHate > _secondaryAttackerHate)
		{
			selectedSlot = 2;
			selectedHate = _primaryAttackerHate;
			selectedTarget = _primaryAttacker;
		}
		else if (_secondaryAttackerHate > 0)
		{
			selectedSlot = 3;
			selectedHate = _secondaryAttackerHate;
			selectedTarget = _secondaryAttacker;
		}
		
		if (_tertiaryAttackerHate > selectedHate)
		{
			selectedSlot = 4;
			selectedHate = _tertiaryAttackerHate;
			selectedTarget = _tertiaryAttacker;
		}
		
		if (selectedHate > 0)
		{
			if (getRandom(100) < 70)
			{
				switch (selectedSlot)
				{
					case 2:
					{
						_primaryAttackerHate = 500;
						break;
					}
					case 3:
					{
						_secondaryAttackerHate = 500;
						break;
					}
					case 4:
					{
						_tertiaryAttackerHate = 500;
						break;
					}
				}
			}
			
			final double distanceToTarget = npc.calculateDistance3D(selectedTarget);
			final double directionToTarget = npc.calculateDirectionTo(selectedTarget);
			SkillHolder skillToCast = null;
			boolean castOnTarget = false;
			
			if (npc.getCurrentHp() < (npc.getMaxHp() * 0.25))
			{
				if (getRandom(100) < 30)
				{
					castOnTarget = true;
					skillToCast = ANTHARAS_MOUTH_ATTACK;
				}
				else if ((getRandom(100) < 80) && (((distanceToTarget < 1423) && (directionToTarget < 188) && (directionToTarget > 172)) || ((distanceToTarget < 802) && (directionToTarget < 194) && (directionToTarget > 166))))
				{
					skillToCast = ANTHARAS_TAIL_ATTACK;
				}
				else if ((getRandom(100) < 40) && (((distanceToTarget < 850) && (directionToTarget < 210) && (directionToTarget > 150)) || ((distanceToTarget < 425) && (directionToTarget < 270) && (directionToTarget > 90))))
				{
					skillToCast = ANTHARAS_DEBUFF;
				}
				else if ((getRandom(100) < 10) && (distanceToTarget < 1100))
				{
					skillToCast = ANTHARAS_JUMP;
				}
				else if (getRandom(100) < 10)
				{
					castOnTarget = true;
					skillToCast = ANTHARAS_METEOR;
				}
				else if (getRandom(100) < 6)
				{
					castOnTarget = true;
					skillToCast = ANTHARAS_BREATH_ATTACK;
				}
				else if (getRandomBoolean())
				{
					castOnTarget = true;
					skillToCast = ANTHARAS_NORMAL_ATTACK_EX;
				}
				else if (getRandom(100) < 5)
				{
					castOnTarget = true;
					skillToCast = getRandomBoolean() ? ANTHARAS_FEAR : ANTHARAS_FEAR_SHORT;
				}
				else
				{
					castOnTarget = true;
					skillToCast = ANTHARAS_NORMAL_ATTACK;
				}
			}
			else if (npc.getCurrentHp() < (npc.getMaxHp() * 0.5))
			{
				if ((getRandom(100) < 80) && (((distanceToTarget < 1423) && (directionToTarget < 188) && (directionToTarget > 172)) || ((distanceToTarget < 802) && (directionToTarget < 194) && (directionToTarget > 166))))
				{
					skillToCast = ANTHARAS_TAIL_ATTACK;
				}
				else if ((getRandom(100) < 40) && (((distanceToTarget < 850) && (directionToTarget < 210) && (directionToTarget > 150)) || ((distanceToTarget < 425) && (directionToTarget < 270) && (directionToTarget > 90))))
				{
					skillToCast = ANTHARAS_DEBUFF;
				}
				else if ((getRandom(100) < 10) && (distanceToTarget < 1100))
				{
					skillToCast = ANTHARAS_JUMP;
				}
				else if (getRandom(100) < 7)
				{
					castOnTarget = true;
					skillToCast = ANTHARAS_METEOR;
				}
				else if (getRandom(100) < 6)
				{
					castOnTarget = true;
					skillToCast = ANTHARAS_BREATH_ATTACK;
				}
				else if (getRandomBoolean())
				{
					castOnTarget = true;
					skillToCast = ANTHARAS_NORMAL_ATTACK_EX;
				}
				else if (getRandom(100) < 5)
				{
					castOnTarget = true;
					skillToCast = getRandomBoolean() ? ANTHARAS_FEAR : ANTHARAS_FEAR_SHORT;
				}
				else
				{
					castOnTarget = true;
					skillToCast = ANTHARAS_NORMAL_ATTACK;
				}
			}
			else if (npc.getCurrentHp() < (npc.getMaxHp() * 0.75))
			{
				if ((getRandom(100) < 80) && (((distanceToTarget < 1423) && (directionToTarget < 188) && (directionToTarget > 172)) || ((distanceToTarget < 802) && (directionToTarget < 194) && (directionToTarget > 166))))
				{
					skillToCast = ANTHARAS_TAIL_ATTACK;
				}
				else if ((getRandom(100) < 10) && (distanceToTarget < 1100))
				{
					skillToCast = ANTHARAS_JUMP;
				}
				else if (getRandom(100) < 5)
				{
					castOnTarget = true;
					skillToCast = ANTHARAS_METEOR;
				}
				else if (getRandom(100) < 6)
				{
					castOnTarget = true;
					skillToCast = ANTHARAS_BREATH_ATTACK;
				}
				else if (getRandomBoolean())
				{
					castOnTarget = true;
					skillToCast = ANTHARAS_NORMAL_ATTACK_EX;
				}
				else if (getRandom(100) < 5)
				{
					castOnTarget = true;
					skillToCast = getRandomBoolean() ? ANTHARAS_FEAR : ANTHARAS_FEAR_SHORT;
				}
				else
				{
					castOnTarget = true;
					skillToCast = ANTHARAS_NORMAL_ATTACK;
				}
			}
			else if ((getRandom(100) < 80) && (((distanceToTarget < 1423) && (directionToTarget < 188) && (directionToTarget > 172)) || ((distanceToTarget < 802) && (directionToTarget < 194) && (directionToTarget > 166))))
			{
				skillToCast = ANTHARAS_TAIL_ATTACK;
			}
			else if (getRandom(100) < 3)
			{
				castOnTarget = true;
				skillToCast = ANTHARAS_METEOR;
			}
			else if (getRandom(100) < 6)
			{
				castOnTarget = true;
				skillToCast = ANTHARAS_BREATH_ATTACK;
			}
			else if (getRandomBoolean())
			{
				castOnTarget = true;
				skillToCast = ANTHARAS_NORMAL_ATTACK_EX;
			}
			else if (getRandom(100) < 5)
			{
				castOnTarget = true;
				skillToCast = getRandomBoolean() ? ANTHARAS_FEAR : ANTHARAS_FEAR_SHORT;
			}
			else
			{
				castOnTarget = true;
				skillToCast = ANTHARAS_NORMAL_ATTACK;
			}
			
			if ((skillToCast != null) && SkillCaster.checkUseConditions(npc, skillToCast.getSkill()))
			{
				if (castOnTarget)
				{
					addSkillCastDesire(npc, selectedTarget, skillToCast.getSkill(), 100);
				}
				else
				{
					npc.getAI().setIntentionCast(skillToCast.getSkill(), npc);
				}
			}
		}
	}
	
	/**
	 * Handles the logic for when a {@code Player} talks to an {@code Npc} for the first time.<br>
	 * This method determines which dialogue file should be displayed.
	 * @param npc The {@code Npc} being interacted with.
	 * @param player The {@code Player} initiating the conversation.
	 * @return A string representing the path to the HTML dialogue file.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		return npc.getId() + ".html";
	}
	
	/**
	 * This is the entry point for the {@code Antharas} class.<br>
	 * It initializes a new instance of the boss entity.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new Antharas();
	}
}
