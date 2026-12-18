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
package ai.areas.Rune.ValleyOfSaints;

import java.util.HashMap;
import java.util.Map;
import java.util.Set;

import org.l2jmobius.gameserver.ai.Intention;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.spawns.NpcSpawnTemplate;
import org.l2jmobius.gameserver.entity.spawns.Spawn;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;

/**
 * Blade, Punishment and Wailing of Splendor (retail saint_ninja AI).<br>
 * When first hit, the main form calls its other self with 80% chance, once. Out of combat both forms blink to another point of their territory every 5 minutes, and the other self leaves after 5 minutes out of combat.
 * @author Mobius
 */
public class SplendorNinjas extends Script
{
	// Main form and its other self.
	private static final Map<Integer, Integer> OTHER_SELF = new HashMap<>();
	static
	{
		OTHER_SELF.put(21524, 21525); // Blade of Splendor
		OTHER_SELF.put(21531, 21658); // Punishment of Splendor
		OTHER_SELF.put(21539, 21540); // Wailing of Splendor
	}
	
	// Skills
	private static final SkillHolder ULTIMATE_EVASION = new SkillHolder(4103, 2);
	private static final SkillHolder TELEPORT_EFFECT = new SkillHolder(4671, 1);
	
	// Misc
	private static final long FIRST_TELEPORT_DELAY = 60000;
	private static final long INTERVAL = 300000;
	
	private SplendorNinjas()
	{
		final Set<Integer> mainForms = OTHER_SELF.keySet();
		addSpawnId(mainForms);
		addSpawnId(OTHER_SELF.values());
		addAttackId(mainForms);
	}
	
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if ((npc == null) || npc.isDead())
		{
			return;
		}
		
		final boolean inCombat = npc.getAI().getIntention() == Intention.ATTACK;
		if (event.equals("DESPAWN"))
		{
			if (inCombat)
			{
				startScriptTimer("DESPAWN", INTERVAL, npc);
			}
			else
			{
				npc.deleteMe();
			}
		}
		else if (event.equals("TELEPORT"))
		{
			if (!inCombat)
			{
				final Spawn spawn = npc.getSpawn();
				final NpcSpawnTemplate spawnTemplate = (spawn == null) ? null : spawn.getNpcSpawnTemplate();
				final Location location = (spawnTemplate == null) ? null : spawnTemplate.getSpawnLocation();
				if (location != null)
				{
					npc.teleToLocation(location);
				}
				
				final Skill teleportEffect = TELEPORT_EFFECT.getSkill();
				if (!npc.isSkillDisabled(teleportEffect))
				{
					npc.doCast(teleportEffect);
				}
			}
			
			startScriptTimer("TELEPORT", INTERVAL, npc);
		}
	}
	
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		if (npc.isScriptValue(0) && (getRandom(100) < 80))
		{
			npc.setScriptValue(1);
			addAttackDesire(addSpawn(OTHER_SELF.get(npc.getId()), npc.getX() + getRandom(20), npc.getY() + getRandom(20), npc.getZ(), npc.getHeading(), false, 0), attacker);
		}
	}
	
	@Override
	public void onSpawn(Npc npc)
	{
		npc.setScriptValue(0);
		npc.doCast(ULTIMATE_EVASION.getSkill());
		startScriptTimer("TELEPORT", FIRST_TELEPORT_DELAY, npc);
		if (!OTHER_SELF.containsKey(npc.getId()))
		{
			startScriptTimer("DESPAWN", INTERVAL, npc);
		}
	}
	
	public static void main(String[] args)
	{
		new SplendorNinjas();
	}
}
