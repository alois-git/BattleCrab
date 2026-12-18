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

import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import org.l2jmobius.gameserver.entity.actor.Attackable;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.network.serverpackets.CreatureSay;

/**
 * This script handles the behavior of monsters that polymorph when they are attacked.<br>
 * It manages the logic for triggering transformations during combat encounters.
 * @author Slyce
 */
public class PolymorphingOnAttack extends Script
{
	private static final Map<Integer, List<Integer>> MOBSPAWNS = new HashMap<>();
	static
	{
		// Next npc, HP percent above and below which it polymorphs (both excluded), chance and message group.
		MOBSPAWNS.put(21258, Arrays.asList(21259, -1, 101, 100, -1)); // Fallen Orc Shaman -> Sharp Talon Tiger (always polymorphs)
		MOBSPAWNS.put(21261, Arrays.asList(21262, 50, 70, 30, 0)); // Ol Mahum Transcender 1st stage
		MOBSPAWNS.put(21262, Arrays.asList(21263, 30, 50, 20, 1)); // Ol Mahum Transcender 2nd stage
		MOBSPAWNS.put(21263, Arrays.asList(21264, 5, 30, 10, 2)); // Ol Mahum Transcender 3rd stage
		MOBSPAWNS.put(21265, Arrays.asList(21271, 50, 70, 30, 0)); // Cave Ant Larva -> Cave Ant
		MOBSPAWNS.put(21266, Arrays.asList(21269, -1, 101, 100, -1)); // Cave Ant Larva -> Cave Ant (always polymorphs)
		MOBSPAWNS.put(21267, Arrays.asList(21270, -1, 101, 100, -1)); // Cave Ant Larva -> Cave Ant Soldier (always polymorphs)
		MOBSPAWNS.put(21271, Arrays.asList(21272, 30, 50, 20, 1)); // Cave Ant -> Cave Ant Soldier
		MOBSPAWNS.put(21272, Arrays.asList(21273, 5, 30, 10, 2)); // Cave Ant Soldier -> Cave Noble Ant
		MOBSPAWNS.put(20832, Arrays.asList(21602, 50, 70, 30, 0)); // Zaken's Pikeman 1st stage
		MOBSPAWNS.put(21602, Arrays.asList(21603, 30, 50, 20, 1)); // Zaken's Pikeman 2nd stage
		MOBSPAWNS.put(20833, Arrays.asList(21605, 50, 70, 30, 0)); // Zaken's Archer 1st stage
		MOBSPAWNS.put(21605, Arrays.asList(21606, 30, 50, 20, 1)); // Zaken's Archer 2nd stage
		MOBSPAWNS.put(20835, Arrays.asList(21608, 50, 70, 30, 0)); // Zaken's Seer 1st stage
		MOBSPAWNS.put(21608, Arrays.asList(21609, 30, 50, 20, 1)); // Zaken's Seer 2nd stage
		MOBSPAWNS.put(20839, Arrays.asList(21611, 50, 70, 30, 0)); // Unpleasant Humming 1st stage
		MOBSPAWNS.put(21611, Arrays.asList(21612, 30, 50, 20, 1)); // Unpleasant Humming 2nd stage
		MOBSPAWNS.put(20840, Arrays.asList(21614, 50, 70, 30, 0)); // Death Flyer 1st stage
		MOBSPAWNS.put(21614, Arrays.asList(21615, 30, 50, 20, 1)); // Death Flyer 2nd stage
		MOBSPAWNS.put(20841, Arrays.asList(21617, 50, 70, 30, 0)); // Fiend Archer 1st stage
		MOBSPAWNS.put(21617, Arrays.asList(21618, 30, 50, 20, 1)); // Fiend Archer 2nd stage
		MOBSPAWNS.put(20842, Arrays.asList(21620, 50, 70, 30, 0)); // Musveren 1st stage
		MOBSPAWNS.put(21620, Arrays.asList(21621, 30, 50, 20, 1)); // Musveren 2nd stage
		MOBSPAWNS.put(20843, Arrays.asList(21623, 50, 70, 30, 0)); // Zaken's Royal Guard 1st stage
		MOBSPAWNS.put(21623, Arrays.asList(21624, 30, 50, 20, 1)); // Zaken's Royal Guard 2nd stage
		MOBSPAWNS.put(20844, Arrays.asList(21626, 50, 70, 30, 0)); // Kaim Vanul 1st stage
		MOBSPAWNS.put(21626, Arrays.asList(21627, 30, 50, 20, 1)); // Kaim Vanul 2nd stage
		MOBSPAWNS.put(20845, Arrays.asList(21629, 50, 70, 30, 0)); // Pirate's Zombie Captain 1st stage
		MOBSPAWNS.put(21629, Arrays.asList(21630, 30, 50, 20, 1)); // Pirate's Zombie Captain 2nd stage
		MOBSPAWNS.put(20846, Arrays.asList(21632, 50, 70, 30, 0)); // Doll Blader 1st stage
		MOBSPAWNS.put(21632, Arrays.asList(21633, 30, 50, 20, 1)); // Doll Blader 2nd stage
		MOBSPAWNS.put(20847, Arrays.asList(21635, 50, 70, 30, 0)); // Vale Master 1st stage
		MOBSPAWNS.put(21635, Arrays.asList(21636, 30, 50, 20, 1)); // Vale Master 2nd stage
		MOBSPAWNS.put(21521, Arrays.asList(21522, 50, 70, 30, -1)); // Claws of Splendor
		MOBSPAWNS.put(21527, Arrays.asList(21528, 50, 70, 30, -1)); // Anger of Splendor
		MOBSPAWNS.put(21533, Arrays.asList(21534, 50, 70, 30, -1)); // Alliance of Splendor
		MOBSPAWNS.put(21537, Arrays.asList(21538, 50, 70, 30, -1)); // Fang of Splendor
	}
	
	protected static final String[][] MOBTEXTS =
	{
		new String[]
		{
			"Enough fooling around. Get ready to die!",
			"You idiot! I've just been toying with you!",
			"Now the fun starts!"
		},
		new String[]
		{
			"I must admit, no one makes my blood boil quite like you do!",
			"Now the battle begins!",
			"Witness my true power!"
		},
		new String[]
		{
			"Prepare to die!",
			"I'll double my strength!",
			"You have more skill than I thought!"
		}
	};
	
	/**
	 * Initializes the attack IDs for polymorphing.<br>
	 * This method populates the internal list of IDs from {@code MOBSPAWNS}.
	 */
	private PolymorphingOnAttack()
	{
		addAttackId(MOBSPAWNS.keySet());
	}
	
	/**
	 * Handles the logic for an {@code Npc} polymorphing when it is attacked.<br>
	 * This method checks if the {@code Npc} should transform based on its health and a random chance.<br>
	 * If the conditions are met, the current {@code Npc} is deleted and replaced by a new one.
	 * @param npc The {@code Npc} being attacked.
	 * @param attacker The {@code Player} who performed the attack.
	 * @param damage The amount of damage dealt to the {@code Npc}.
	 * @param isSummon A boolean indicating if the attack came from a summon.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		if (npc.isSpawned() && !npc.isDead())
		{
			final List<Integer> tmp = MOBSPAWNS.get(npc.getId());
			final int hpPercent = (int) ((npc.getCurrentHp() * 100) / npc.getMaxHp());
			if ((tmp != null) && (hpPercent > tmp.get(1)) && (hpPercent < tmp.get(2)) && (getRandom(100) < tmp.get(3)))
			{
				if (tmp.get(4) >= 0)
				{
					npc.broadcastPacket(new CreatureSay(npc, ChatType.NPC_GENERAL, getRandomEntry(MOBTEXTS[tmp.get(4)])));
				}
				
				npc.deleteMe();
				final Attackable newNpc = addSpawn(tmp.get(0), npc.getX(), npc.getY(), npc.getZ() + 20, npc.getHeading(), false, 0, true).asAttackable();
				final Creature originalAttacker = isSummon ? attacker.getSummon() : attacker;
				newNpc.setRunning();
				newNpc.addDamageHate(originalAttacker, 0, 500);
				newNpc.getAI().setIntentionAttack(originalAttacker);
			}
		}
	}
	
	/**
	 * This is the main entry point for the {@code PolymorphingOnAttack} class.<br>
	 * It initializes a new instance of the script to start the logic.
	 * @param args Command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new PolymorphingOnAttack();
	}
}
