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
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;
import org.l2jmobius.gameserver.network.enums.ChatType;

/**
 * Orc overlords with the retail SpecialSkill parameter call on their Ultimate Buff when they are about to fall.<br>
 * Below 30% HP, each hit has a 10% chance to make an overlord shout and cast it, unless it is already active.
 * @author Mobius
 */
public class SpecialSkillMonsters extends Script
{
	private static final int[] NPCS =
	{
		20270, // Breka Orc Overlord
		20495, // Turek Orc Warlord
		20588, // Timak Orc Overlord
		20778, // Ragna Orc Overlord
		21116, // Hames Orc Overlord
	};
	private static final SkillHolder ULTIMATE_BUFF = new SkillHolder(4318, 1);
	private static final String[] MESSAGES =
	{
		"Dear ultimate power!!!",
		"I never thought I'd use this against a novice!",
		"You won't take me down easily.",
		"The battle has just begun!"
	};
	
	private SpecialSkillMonsters()
	{
		addAttackId(NPCS);
	}
	
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		if ((npc.getCurrentHp() > (npc.getMaxHp() * 0.3)) || (getRandom(100) >= 10) || npc.isAffectedBySkill(ULTIMATE_BUFF.getSkillId()))
		{
			return;
		}
		
		npc.broadcastSay(ChatType.NPC_GENERAL, getRandomEntry(MESSAGES));
		npc.setTarget(npc);
		npc.doCast(ULTIMATE_BUFF.getSkill());
	}
	
	public static void main(String[] args)
	{
		new SpecialSkillMonsters();
	}
}
