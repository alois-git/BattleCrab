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

import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.instance.Monster;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;

/**
 * Couple monsters heal and empower themselves when their partner falls next to them, then turn on their current target.
 * @author Mobius
 */
public class CoupleMonsters extends Script
{
	private static final int CHAKRAM_BEETLE = 21432;
	private static final int JAMADHR_BEETLE = 21433;
	private static final int PARTNER_RANGE = 100;
	private static final String EVENT_SELF_BUFF = "SELF_BUFF";
	
	private CoupleMonsters()
	{
		addKillId(CHAKRAM_BEETLE, JAMADHR_BEETLE);
	}
	
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if (event.equals(EVENT_SELF_BUFF) && (npc != null) && !npc.isDead())
		{
			final WorldObject target = npc.getTarget();
			castOnSelf(npc.asMonster(), npc.getParameters().getSkillHolder("SelfBuff"));
			npc.setTarget(target);
		}
	}
	
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		final Monster monster = npc.asMonster();
		if (monster.hasMinions())
		{
			for (Monster minion : monster.getMinionList().getSpawnedMinions())
			{
				avenge(minion, npc);
			}
		}
		
		final Monster leader = monster.getLeader();
		if (leader != null)
		{
			avenge(leader, npc);
		}
	}
	
	private void avenge(Monster partner, Npc fallen)
	{
		if (partner.isDead() || (partner.calculateDistance3D(fallen) >= PARTNER_RANGE))
		{
			return;
		}
		
		final WorldObject target = partner.getTarget();
		final Skill heal = castOnSelf(partner, partner.getParameters().getSkillHolder("MagicHeal"));
		if (heal == null)
		{
			castOnSelf(partner, partner.getParameters().getSkillHolder("SelfBuff"));
		}
		else
		{
			// The buff follows once the heal is cast.
			startScriptTimer(EVENT_SELF_BUFF, heal.getHitTime() + 500, partner);
		}
		
		if ((target != null) && target.isCreature())
		{
			final Creature creature = target.asCreature();
			partner.clearAggroList();
			partner.addDamageHate(creature, 0, 1000);
			partner.getAI().setIntentionAttack(creature);
		}
	}
	
	/**
	 * Casts a skill on the monster itself when it can afford it.
	 * @param monster The casting monster.
	 * @param holder The skill to cast, {@code null} when the monster has none.
	 * @return The cast skill, or {@code null} when nothing was cast.
	 */
	private Skill castOnSelf(Monster monster, SkillHolder holder)
	{
		if (holder == null)
		{
			return null;
		}
		
		final Skill skill = holder.getSkill();
		if ((monster.getCurrentMp() <= skill.getMpConsume()) || (monster.getCurrentHp() <= skill.getHpConsume()) || monster.isSkillDisabled(skill))
		{
			return null;
		}
		
		monster.setTarget(monster);
		monster.doCast(skill);
		return skill;
	}
	
	public static void main(String[] args)
	{
		new CoupleMonsters();
	}
}
