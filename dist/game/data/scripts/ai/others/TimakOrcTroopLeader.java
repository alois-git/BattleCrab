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
package ai.others;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.holders.npc.MinionHolder;
import org.l2jmobius.gameserver.entity.actor.instance.Monster;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.network.enums.ChatType;

/**
 * This class defines the artificial intelligence behavior for the Timak Orc Troop Leader.<br>
 * It handles the specific actions and logic for this NPC type within the game world.
 * @author Mobius
 */
public class TimakOrcTroopLeader extends Script
{
	private static final int TIMAK_ORC_TROOP_LEADER = 20767;
	private static final String[] ON_ATTACK_MSG =
	{
		"Come out, you children of darkness!",
		"Show yourselves!",
		"Destroy the enemy, my brothers!",
		"Forces of darkness! Follow me!"
	};
	
	/**
	 * Private constructor for the {@code TimakOrcTroopLeader} class.<br>
	 * This constructor initializes the script and registers the attack ID.<br>
	 * It prevents other classes from creating new instances of this class.
	 */
	private TimakOrcTroopLeader()
	{
		addAttackId(TIMAK_ORC_TROOP_LEADER);
	}
	
	/**
	 * Handles the logic when an {@code Npc} is attacked.<br>
	 * This method may trigger a minion summon if certain conditions are met.
	 * @param npc The {@code Npc} being attacked.
	 * @param attacker The {@code Player} who performed the attack.
	 * @param damage The amount of damage dealt to the {@code Npc}.
	 * @param isSummon A boolean indicating if the attack was a summon action.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		// Retail calls the whole troop at once, with the SummonPrivateRate chance per hit, only once per spawn.
		if (!npc.isMonster() || !npc.isScriptValue(0))
		{
			return;
		}
		
		final Monster monster = npc.asMonster();
		if (monster.isTeleporting() || (getRandom(100) >= npc.getTemplate().getParameters().getInt("SummonPrivateRate", 0)))
		{
			return;
		}
		
		npc.setScriptValue(1);
		npc.broadcastSay(ChatType.NPC_GENERAL, getRandomEntry(ON_ATTACK_MSG));
		for (MinionHolder is : npc.getTemplate().getParameters().getMinionList("Privates"))
		{
			for (int i = 0; i < is.getCount(); i++)
			{
				addMinion(monster, is.getId());
			}
		}
	}
	
	/**
	 * This is the entry point for the {@code TimakOrcTroopLeader} class.<br>
	 * It initializes a new instance of the script.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new TimakOrcTroopLeader();
	}
}
