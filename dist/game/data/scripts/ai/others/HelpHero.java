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
 * Breka Orc Shaman calls the hero of its HelpHeroSilhouette parameter to the rescue of a player in danger.<br>
 * A player below 20% HP hitting it has a 3% chance to bring the hero next to it, the hero fights the monster for 15 seconds.
 * @author Mobius
 */
public class HelpHero extends Script
{
	private static final int BREKA_ORC_SHAMAN = 20269;
	private static final String TIMER = "HERO_SAY";
	private static final String[] HERO_MESSAGES =
	{
		"Your treatment of weaklings is unforgivable!",
		"I'm here to help you! Hi yah!",
		"Justice will be served!",
		"On to immortal glory!",
		"Justice always avenges the powerless!",
		"Are you hurt? Hang in there, we've almost got them!",
		"Why should I tell you my name, you creep!?"
	};
	
	private HelpHero()
	{
		addAttackId(BREKA_ORC_SHAMAN);
	}
	
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if (event.equals(TIMER) && (npc != null) && !npc.isDead())
		{
			npc.broadcastSay(ChatType.NPC_GENERAL, getRandomEntry(HERO_MESSAGES));
		}
	}
	
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		if (isSummon || (attacker.getCurrentHp() >= (attacker.getMaxHp() * 0.2)) || (getRandom(100) >= 3))
		{
			return;
		}
		
		final Npc hero = addSpawn(npc.getParameters().getInt("HelpHeroSilhouette"), npc.getX() + 80, npc.getY() + 80, npc.getZ(), 0, false, 15000);
		hero.setTarget(npc);
		hero.asAttackable().addDamageHate(npc, 0, 1000);
		hero.getAI().setIntentionAttack(npc);
		
		final SkillHolder heroSkill = hero.getParameters().getSkillHolder("HeroSkill");
		if (heroSkill != null)
		{
			hero.doCast(heroSkill.getSkill());
		}
		
		startScriptTimer(TIMER, 8000, hero);
	}
	
	public static void main(String[] args)
	{
		new HelpHero();
	}
}
