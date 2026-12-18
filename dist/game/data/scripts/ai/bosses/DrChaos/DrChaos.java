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
package ai.bosses.DrChaos;

import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.instance.GrandBoss;
import org.l2jmobius.gameserver.managers.GrandBossManager;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.network.serverpackets.PlaySound;
import org.l2jmobius.gameserver.network.serverpackets.SocialAction;
import org.l2jmobius.gameserver.network.serverpackets.SpecialCamera;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class manages the AI behavior for the {@code DrChaos} boss in Pavel's Ruins.<br>
 * It handles paranoia escalation, cinematic transformations into a Chaos Golem, and respawn logic via {@code GrandBossManager}.<br>
 * The script also controls the spawning and despawning of both boss forms.
 * @author BazookaRpm
 */
public class DrChaos extends Script
{
	// NPC identifiers.
	private static final int DOCTOR_CHAOS_NPC_ID = 32033;
	private static final int CHAOS_GOLEM_NPC_ID = 25512;
	
	// Boss states.
	private static final byte STATUS_NORMAL = 0; // Dr. Chaos is in NPC form.
	private static final byte STATUS_CRAZY = 1; // Dr. Chaos is in Chaos Golem form.
	private static final byte STATUS_DEAD = 2; // Dr. Chaos is dead and waiting for respawn.
	
	// Locations.
	private static final Location CHAOS_SPAWN_LOCATION = new Location(96320, -110912, -3328, 8191);
	private static final Location CHAOS_RETURN_LOCATION = new Location(96320, -110912, -3328);
	private static final Location CHAOS_MOVE_LOCATION = new Location(95928, -110671, -3340);
	private static final Location CHAOS_BOX_LOCATION = new Location(96323, -110914, -3328);
	private static final Location CHAOS_GOLEM_SPAWN_LOCATION = new Location(96080, -110822, -3343);
	
	// Timers and delays.
	private static final int GOLEM_DESPAWN_CHECK_DELAY_MS = 60000;
	private static final int GOLEM_INACTIVITY_LIMIT_MS = 1800000; // 30 minutes.
	private static final int PARANOIA_TICK_DELAY_MS = 1000;
	private static final int DISTANCE_CHECK_DELAY_MS = 10000;
	
	// Paranoia configuration.
	private static final int PARANOIA_INITIAL_TIME_SECONDS = 30;
	private static final int PARANOIA_FIRST_MESSAGE_THRESHOLD = 15;
	private static final int PARANOIA_SECOND_MESSAGE_UPPER_BOUND = 20;
	private static final int PARANOIA_THIRD_MESSAGE_UPPER_BOUND = 10;
	private static final int PARANOIA_RANGE = 500;
	
	// Distance limits.
	private static final int CHAOS_RETURN_DISTANCE = 2000;
	private static final int DISTANCE_CHECK_LIMIT = 10000;
	
	// Respawn configuration.
	private static final int BASE_RESPAWN_HOURS = 36;
	private static final int RANDOM_RESPAWN_VARIATION_HOURS = 24;
	private static final int MILLIS_PER_HOUR = 3600000;
	
	// Runtime state.
	private long _lastGolemAttackTime = 0;
	private int _paranoiaCountdown;
	
	/**
	 * Initializes the {@code DrChaos} script and registers necessary NPC IDs.<br>
	 * This constructor sets up spawn and attack identifiers for both boss forms.<br>
	 * It also checks the current status of the Chaos Golem to handle respawning or transformation logic.
	 */
	public DrChaos()
	{
		addFirstTalkId(DOCTOR_CHAOS_NPC_ID);
		addSpawnId(DOCTOR_CHAOS_NPC_ID);
		addKillId(CHAOS_GOLEM_NPC_ID);
		addAttackId(CHAOS_GOLEM_NPC_ID);
		
		final GrandBossManager bossManager = GrandBossManager.getInstance();
		final StatSet info = bossManager.getStatSet(CHAOS_GOLEM_NPC_ID);
		final int status = bossManager.getStatus(CHAOS_GOLEM_NPC_ID);
		
		if (status == STATUS_DEAD)
		{
			if (info != null)
			{
				final long remaining = info.getLong("respawn_time") - System.currentTimeMillis();
				if (remaining > 0)
				{
					startScriptTimer("reset_drchaos", remaining, false);
				}
				else
				{
					addSpawn(DOCTOR_CHAOS_NPC_ID, CHAOS_SPAWN_LOCATION, false, 0, false);
					bossManager.setStatus(CHAOS_GOLEM_NPC_ID, STATUS_NORMAL);
				}
			}
			else
			{
				// Missing StatSet for DEAD status, fallback to NORMAL spawn.
				addSpawn(DOCTOR_CHAOS_NPC_ID, CHAOS_SPAWN_LOCATION, false, 0, false);
				bossManager.setStatus(CHAOS_GOLEM_NPC_ID, STATUS_NORMAL);
			}
		}
		else if (status == STATUS_CRAZY)
		{
			if (info != null)
			{
				final int locX = info.getInt("loc_x");
				final int locY = info.getInt("loc_y");
				final int locZ = info.getInt("loc_z");
				final int heading = info.getInt("heading");
				final int currentHp = info.getInt("currentHP");
				final int currentMp = info.getInt("currentMP");
				
				final GrandBoss golem = (GrandBoss) addSpawn(CHAOS_GOLEM_NPC_ID, new Location(locX, locY, locZ, heading), false, 0, false);
				bossManager.addBoss(golem);
				
				golem.setCurrentHpMp(currentHp, currentMp);
				golem.setRunning();
				
				_lastGolemAttackTime = System.currentTimeMillis();
				startScriptTimer("golem_despawn", GOLEM_DESPAWN_CHECK_DELAY_MS, golem, true);
			}
			else
			{
				// Missing StatSet for CRAZY status, fallback to NORMAL spawn.
				addSpawn(DOCTOR_CHAOS_NPC_ID, CHAOS_SPAWN_LOCATION, false, 0, false);
				bossManager.setStatus(CHAOS_GOLEM_NPC_ID, STATUS_NORMAL);
			}
		}
		else
		{
			addSpawn(DOCTOR_CHAOS_NPC_ID, CHAOS_SPAWN_LOCATION, false, 0, false);
		}
	}
	
	/**
	 * Handles specific logic for various boss events.<br>
	 * This method processes actions like spawning the golem and managing paranoia levels.<br>
	 * It also handles cinematic camera effects and NPC movement.
	 * @param event The name of the event to trigger.
	 * @param npc The {@code Npc} instance involved in the event.
	 * @param player The {@code Player} instance involved in the event.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case "reset_drchaos":
			{
				GrandBossManager.getInstance().setStatus(CHAOS_GOLEM_NPC_ID, STATUS_NORMAL);
				addSpawn(DOCTOR_CHAOS_NPC_ID, CHAOS_SPAWN_LOCATION, false, 0, false);
				break;
			}
			case "golem_despawn":
			{
				// Despawn the Chaos Golem after 30 minutes of inactivity since last hit.
				if ((npc != null) && (npc.getId() == CHAOS_GOLEM_NPC_ID) && ((_lastGolemAttackTime + GOLEM_INACTIVITY_LIMIT_MS) < System.currentTimeMillis()))
				{
					final Npc chaos = addSpawn(DOCTOR_CHAOS_NPC_ID, CHAOS_SPAWN_LOCATION, false, 0, false);
					GrandBossManager.getInstance().setStatus(CHAOS_GOLEM_NPC_ID, STATUS_NORMAL);
					
					// Cancel the despawn timer associated with the golem.
					cancelScriptTimer("golem_despawn", chaos);
					cancelScriptTimers("DISTANCE_CHECK");
					
					npc.deleteMe();
				}
				break;
			}
			case "1":
			{
				npc.broadcastPacket(new SocialAction(npc.getObjectId(), 2));
				npc.broadcastPacket(new SpecialCamera(npc, 1, -200, 15, 5500, 1000, 13500, 0, 0, 0, 0, 0));
				break;
			}
			case "2":
			{
				npc.broadcastPacket(new SocialAction(npc.getObjectId(), 3));
				break;
			}
			case "3":
			{
				npc.broadcastPacket(new SocialAction(npc.getObjectId(), 1));
				break;
			}
			case "4":
			{
				npc.broadcastPacket(new SpecialCamera(npc, 1, -150, 10, 3500, 1000, 5000, 0, 0, 0, 0, 0));
				npc.getAI().setIntentionMoveTo(CHAOS_MOVE_LOCATION);
				break;
			}
			case "5":
			{
				final GrandBoss golem = (GrandBoss) addSpawn(CHAOS_GOLEM_NPC_ID, CHAOS_GOLEM_SPAWN_LOCATION, false, 0, false);
				GrandBossManager.getInstance().addBoss(golem);
				startScriptTimer("DISTANCE_CHECK", DISTANCE_CHECK_DELAY_MS, golem, true);
				golem.broadcastPacket(new SpecialCamera(npc, 30, 200, 20, 6000, 700, 8000, 0, 0, 0, 0, 0));
				golem.broadcastPacket(new SocialAction(npc.getObjectId(), 1));
				golem.broadcastPacket(new PlaySound(1, "Rm03_A", 0, 0, 0, 0, 0));
				
				_lastGolemAttackTime = System.currentTimeMillis();
				startScriptTimer("golem_despawn", GOLEM_DESPAWN_CHECK_DELAY_MS, golem, true);
				
				npc.deleteMe();
				break;
			}
			case "paranoia_activity":
			{
				if (GrandBossManager.getInstance().getStatus(CHAOS_GOLEM_NPC_ID) == STATUS_NORMAL)
				{
					World.forEachVisibleObjectInRange(npc, Player.class, PARANOIA_RANGE, nearbyPlayer ->
					{
						if (nearbyPlayer.isDead())
						{
							return;
						}
						
						_paranoiaCountdown -= 1;
						
						if (_paranoiaCountdown == PARANOIA_FIRST_MESSAGE_THRESHOLD)
						{
							npc.broadcastSay(ChatType.NPC_GENERAL, "How dare you trespass into my territory! Have you no fear?");
						}
						
						if (_paranoiaCountdown <= 0)
						{
							crazyMidgetBecomesAngry(npc);
						}
					});
				}
				
				if (npc.calculateDistance2D(CHAOS_RETURN_LOCATION) > CHAOS_RETURN_DISTANCE)
				{
					if (npc.isAttackable())
					{
						npc.asAttackable().clearAggroList();
					}
					npc.getAI().setIntentionMoveTo(CHAOS_RETURN_LOCATION);
				}
				break;
			}
			case "DISTANCE_CHECK":
			{
				if ((npc == null) || npc.isDead())
				{
					cancelScriptTimers("DISTANCE_CHECK");
				}
				else if (npc.calculateDistance2D(npc.getSpawn()) > DISTANCE_CHECK_LIMIT)
				{
					if (npc.isAttackable())
					{
						npc.asAttackable().clearAggroList();
					}
					npc.teleToLocation(npc.getSpawn(), false);
				}
				break;
			}
		}
	}
	
	/**
	 * Handles the dialogue sequence when a player first speaks to the NPC.<br>
	 * It checks the current paranoia level and returns the appropriate HTML message.<br>
	 * If the countdown reaches zero, it triggers the boss becoming angry.
	 * @param npc The {@code Npc} instance of Doctor Chaos.
	 * @param player The {@code Player} who initiated the conversation.
	 * @return A {@code String} containing the HTML dialogue or an empty string.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		String htmlText = "";
		if (GrandBossManager.getInstance().getStatus(CHAOS_GOLEM_NPC_ID) == STATUS_NORMAL)
		{
			_paranoiaCountdown -= 1 + getRandom(5);
			
			if ((_paranoiaCountdown > PARANOIA_SECOND_MESSAGE_UPPER_BOUND) && (_paranoiaCountdown <= PARANOIA_INITIAL_TIME_SECONDS))
			{
				htmlText = "<html><body>Doctor Chaos:<br>What?! Who are you? How did you come here?<br>You really look suspicious... Aren't those filthy members of Black Anvil guild send you? No? Mhhhhh... I don't trust you!</body></html>";
			}
			else if ((_paranoiaCountdown > PARANOIA_THIRD_MESSAGE_UPPER_BOUND) && (_paranoiaCountdown <= PARANOIA_SECOND_MESSAGE_UPPER_BOUND))
			{
				htmlText = "<html><body>Doctor Chaos:<br>Why are you standing here? Don't you see it's a private propertie? Don't look at him with those eyes... Did you smile?! Don't make fun of me! He will ... destroy ... you ... if you continue!</body></html>";
			}
			else if ((_paranoiaCountdown > 0) && (_paranoiaCountdown <= PARANOIA_THIRD_MESSAGE_UPPER_BOUND))
			{
				htmlText = "<html><body>Doctor Chaos:<br>I know why you are here, traitor! He discovered your plans! You are assassin ... sent by the Black Anvil guild! But you won't kill the Emperor of Evil!</body></html>";
			}
			else if (_paranoiaCountdown <= 0)
			{
				crazyMidgetBecomesAngry(npc);
			}
		}
		
		return htmlText;
	}
	
	/**
	 * Initializes the boss state when it first appears in the world.<br>
	 * Sets the initial paranoia countdown and starts necessary timers.<br>
	 * This method prepares the {@code Npc} for its active behavior.
	 * @param npc The {@code Npc} instance that was just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		_paranoiaCountdown = PARANOIA_INITIAL_TIME_SECONDS;
		
		startScriptTimer("paranoia_activity", PARANOIA_TICK_DELAY_MS, npc, true);
		
		startScriptTimer("DISTANCE_CHECK", DISTANCE_CHECK_DELAY_MS, npc, true);
	}
	
	/**
	 * Handles the logic when an {@code Npc} is killed.<br>
	 * This method manages boss respawn timers and updates the {@code GrandBossManager}.<br>
	 * It also cancels active quest timers related to the boss.
	 * @param npc The {@code Npc} that was killed.
	 * @param player The {@code Player} who dealt the killing blow.
	 * @param isPet Whether the kill was performed by a pet.
	 */
	@Override
	public void onKill(Npc npc, Player player, boolean isPet)
	{
		cancelScriptTimer("golem_despawn", npc);
		npc.broadcastSay(ChatType.NPC_GENERAL, "Urggh! You will pay dearly for this insult.");
		
		final long respawnTime = (BASE_RESPAWN_HOURS + getRandom(-RANDOM_RESPAWN_VARIATION_HOURS, RANDOM_RESPAWN_VARIATION_HOURS)) * MILLIS_PER_HOUR;
		
		final GrandBossManager bossManager = GrandBossManager.getInstance();
		bossManager.setStatus(CHAOS_GOLEM_NPC_ID, STATUS_DEAD);
		startScriptTimer("reset_drchaos", respawnTime, false);
		
		StatSet info = bossManager.getStatSet(CHAOS_GOLEM_NPC_ID);
		if (info == null)
		{
			info = new StatSet();
		}
		info.set("respawn_time", System.currentTimeMillis() + respawnTime);
		bossManager.setStatSet(CHAOS_GOLEM_NPC_ID, info);
		
		cancelScriptTimers("DISTANCE_CHECK");
	}
	
	/**
	 * Handles the logic when an {@code Npc} attacks a {@code Player}.<br>
	 * This method updates the last attack time and occasionally triggers random NPC dialogue.
	 * @param npc The {@code Npc} performing the attack.
	 * @param victim The {@code Player} receiving the damage.
	 * @param damage The amount of damage dealt to the victim.
	 * @param isPet Whether the attack was performed by a pet.
	 */
	@Override
	public void onAttack(Npc npc, Player victim, int damage, boolean isPet)
	{
		if (npc == null)
		{
			return;
		}
		
		_lastGolemAttackTime = System.currentTimeMillis();
		
		final int chance = getRandom(300);
		if (chance < 3)
		{
			String message;
			switch (chance)
			{
				case 0:
				{
					message = "Bwah-ha-ha! Your doom is at hand! Behold the Ultra Secret Super Weapon!";
					break;
				}
				case 1:
				{
					message = "Foolish, insignificant creatures! How dare you challenge me!";
					break;
				}
				default:
				{
					message = "I see that none will challenge me now!";
					break;
				}
			}
			
			npc.broadcastSay(ChatType.NPC_GENERAL, message);
		}
	}
	
	/**
	 * Triggers the transition when the NPC becomes angry.<br>
	 * Updates the {@code GrandBossManager} status to {@code STATUS_CRAZY}.<br>
	 * Cancels the paranoia quest timer and moves the {@code Npc} to a specific location.<br>
	 * Plays a dialogue message and starts several new quest timers.
	 * @param npc The {@code Npc} instance that is becoming angry.
	 */
	private void crazyMidgetBecomesAngry(Npc npc)
	{
		if (GrandBossManager.getInstance().getStatus(CHAOS_GOLEM_NPC_ID) == STATUS_NORMAL)
		{
			GrandBossManager.getInstance().setStatus(CHAOS_GOLEM_NPC_ID, STATUS_CRAZY);
			
			cancelScriptTimer("paranoia_activity", npc);
			
			npc.getAI().setIntentionMoveTo(CHAOS_BOX_LOCATION);
			npc.broadcastSay(ChatType.NPC_GENERAL, "Fools! Why haven't you fled yet? Prepare to learn a lesson!");
			
			startScriptTimer("1", 2000, npc, false);
			startScriptTimer("2", 4000, npc, false);
			startScriptTimer("3", 6500, npc, false);
			startScriptTimer("4", 12500, npc, false);
			startScriptTimer("5", 17000, npc, false);
		}
	}
	
	/**
	 * This is the entry point for the {@code DrChaos} script.<br>
	 * It initializes a new instance of the {@code DrChaos} class.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new DrChaos();
	}
}
