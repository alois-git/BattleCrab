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
package conquerablehalls.FortressOfTheDead;

import java.util.HashMap;
import java.util.Map;
import java.util.Map.Entry;

import org.l2jmobius.commons.threads.ThreadPool;
import org.l2jmobius.gameserver.data.sql.ClanTable;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.clan.Clan;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.ClanHallSiegeEngine;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.taskmanagers.GameTimeTaskManager;

/**
 * This class handles the siege logic for the {@code FortressOfTheDead} clan hall.<br>
 * It manages the mechanics and progression of the fortress conquest.
 * @author BiggBoss, Mobius
 */
public class FortressOfTheDead extends ClanHallSiegeEngine
{
	private static final int LIDIA = 35629;
	private static final int ALFRED = 35630;
	private static final int GISELLE = 35631;
	
	private static Map<Integer, Integer> _damageToLidia = new HashMap<>();
	
	/**
	 * Initializes the {@code FortressOfTheDead} siege engine.<br>
	 * This constructor registers specific NPC IDs for spawning, attacking, and killing.<br>
	 * It sets up the initial state for the fortress siege mechanics.
	 */
	public FortressOfTheDead()
	{
		super(FORTRESS_OF_DEAD);
		addKillId(LIDIA);
		addKillId(ALFRED);
		addKillId(GISELLE);
		
		addSpawnId(LIDIA);
		addSpawnId(ALFRED);
		addSpawnId(GISELLE);
		
		addAttackId(LIDIA);
	}
	
	/**
	 * This method is called when a new siege begins.<br>
	 * It clears the {@code _damageToLidia} map so only damage from this war counts.
	 */
	@Override
	public void onSiegeStarts()
	{
		_damageToLidia.clear();
		super.onSiegeStarts();
	}
	
	/**
	 * This method is called when an {@code Npc} spawns.<br>
	 * It triggers specific dialogue for unique NPCs based on their IDs.<br>
	 * These messages are broadcast to all nearby players.
	 * @param npc The {@code Npc} instance that has just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		final int npcId = npc.getId();
		if (npcId == LIDIA)
		{
			npc.broadcastSay(ChatType.NPC_SHOUT, "Hmm, those who are not of the bloodline are coming this way to take over the castle?! Humph! The bitter grudges of the dead. You must not make light of their power!");
		}
		else if (npcId == ALFRED)
		{
			npc.broadcastSay(ChatType.NPC_SHOUT, "Heh Heh... I see that the feast has begun! Be wary! The curse of the Hellmann family has poisoned this land!");
		}
		else if (npcId == GISELLE)
		{
			npc.broadcastSay(ChatType.NPC_SHOUT, "Arise, my faithful servants! You, my people who have inherited the blood. It is the calling of my daughter. The feast of blood will now begin!");
		}
	}
	
	/**
	 * Handles the logic when an {@code Npc} is attacked.<br>
	 * This method updates the total damage dealt by a clan during a siege.<br>
	 * It checks if the {@code Player} belongs to a valid attacking clan.
	 * @param npc The {@code Npc} being attacked.
	 * @param attacker The {@code Player} who performed the attack.
	 * @param damage The amount of damage dealt in this instance.
	 * @param isSummon Whether the attack was performed by a summon.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		if (!_hall.isInSiege())
		{
			return;
		}
		
		synchronized (this)
		{
			final Clan clan = attacker.getClan();
			if ((clan != null) && checkIsAttacker(clan))
			{
				final int id = clan.getId();
				if ((id > 0) && _damageToLidia.containsKey(id))
				{
					int newDamage = _damageToLidia.get(id);
					newDamage += damage;
					_damageToLidia.put(id, newDamage);
				}
				else
				{
					_damageToLidia.put(id, damage);
				}
			}
		}
	}
	
	/**
	 * This method is called when an {@code Npc} is killed during a siege.<br>
	 * It handles specific dialogue and logic based on which {@code Npc} died.
	 * @param npc The {@code Npc} that was just killed.
	 * @param killer The {@code Player} who dealt the killing blow.
	 * @param isSummon Indicates if the kill was performed by a summon.
	 */
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		if (!_hall.isInSiege())
		{
			return;
		}
		
		final int npcId = npc.getId();
		if ((npcId == ALFRED) || (npcId == GISELLE))
		{
			npc.broadcastSay(ChatType.NPC_SHOUT, "Aargh...! If I die, then the magic force field of blood will...!");
		}
		
		if (npcId == LIDIA)
		{
			npc.broadcastSay(ChatType.NPC_SHOUT, "Grarr! For the next 2 minutes or so, the game arena are will be cleaned. Throw any items you don't need to the floor now.");
			_missionAccomplished = true;
			synchronized (this)
			{
				cancelSiegeTask();
				endSiege();
			}
		}
	}
	
	/**
	 * Registration closes two hours before the battle.
	 * @return how long before the battle registration closes, in milliseconds
	 */
	@Override
	protected long getRegistrationLeadTime()
	{
		return 7200000;
	}
	
	/**
	 * Identifies the winning clan for the siege.<br>
	 * This method finds the clan that dealt the highest amount of damage to {@code LIDIA}.
	 * @return the {@code Clan} object representing the winner.
	 */
	@Override
	public Clan getWinner()
	{
		int counter = 0;
		int damagest = 0;
		for (Entry<Integer, Integer> e : _damageToLidia.entrySet())
		{
			final int damage = e.getValue();
			if (damage > counter)
			{
				counter = damage;
				damagest = e.getKey();
			}
		}
		
		return ClanTable.getInstance().getClan(damagest);
	}
	
	/**
	 * Starts the siege event for the Fortress of the Dead.<br>
	 * This method checks if the current game time is between 0 and 6.<br>
	 * If it is not night, it schedules the siege to start later.<br>
	 * Otherwise, it calls {@code super.startSiege()} to begin the event.
	 */
	@Override
	public void startSiege()
	{
		// Siege must start at night
		final int hoursLeft = (GameTimeTaskManager.getInstance().getGameTime() / 60) % 24;
		if ((hoursLeft < 0) || (hoursLeft > 6))
		{
			cancelSiegeTask();
			final long scheduleTime = (24 - hoursLeft) * 10 * 60000;
			_siegeTask = ThreadPool.schedule(new SiegeStarts(), scheduleTime);
		}
		else
		{
			super.startSiege();
		}
	}
	
	/**
	 * This is the main entry point for the application.<br>
	 * It initializes a new instance of {@code FortressOfTheDead}.
	 * @param args Command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new FortressOfTheDead();
	}
}
