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

import org.l2jmobius.gameserver.entity.actor.Attackable;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.holders.npc.MinionHolder;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * Monsters with the retail SummonPrivateRate parameter may call their privates when they die.<br>
 * The privates appear where the monster fell and attack its killer.
 * @author Mobius
 */
public class SummonPrivatesOnDeath extends Script
{
	private static final int[] NPCS =
	{
		21652, // Scarlet Stakato Noble
		21653, // Assassin Beetle
		21654, // Necromancer of Destruction
		21655, // Arimanes of Destruction
		21656, // Ashuras of Destruction
		21657, // Magma Drake
	};
	
	private SummonPrivatesOnDeath()
	{
		addKillId(NPCS);
	}
	
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		final StatSet parameters = npc.getParameters();
		if (getRandom(100) >= parameters.getInt("SummonPrivateRate", 0))
		{
			return;
		}
		
		final Creature attacker = isSummon && (killer.getSummon() != null) ? killer.getSummon() : killer;
		for (MinionHolder privates : parameters.getMinionList("Privates"))
		{
			for (int i = 0; i < privates.getCount(); i++)
			{
				final Attackable newNpc = addSpawn(privates.getId(), npc.getX(), npc.getY(), npc.getZ() + 20, npc.getHeading(), false, 0, true).asAttackable();
				newNpc.setRunning();
				newNpc.addDamageHate(attacker, 0, 500);
				newNpc.getAI().setIntentionAttack(attacker);
			}
		}
	}
	
	public static void main(String[] args)
	{
		new SummonPrivatesOnDeath();
	}
}
