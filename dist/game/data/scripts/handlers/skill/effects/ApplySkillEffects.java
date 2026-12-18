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
package handlers.skill.effects;

import java.util.ArrayList;
import java.util.List;

import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the application of various effects triggered by a {@code Skill}.<br>
 * It processes and executes the mechanics associated with specific skill instances.<br>
 * Use this class to manage how skills interact with {@code Creature} entities.
 * @author Mobius
 */
public class ApplySkillEffects extends AbstractEffect
{
	private final List<SkillHolder> _skills = new ArrayList<>();
	
	/**
	 * Creates a new effect that applies specific skills to an entity.<br>
	 * It parses skill data from the {@code params} set.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public ApplySkillEffects(StatSet params)
	{
		final String skills = params.getString("skills", null);
		if (skills != null)
		{
			for (String skill : skills.split(";"))
			{
				_skills.add(new SkillHolder(Integer.parseInt(skill.split(",")[0]), Integer.parseInt(skill.split(",")[1])));
			}
		}
	}
	
	/**
	 * Checks if the effect is triggered instantly.<br>
	 * This method always returns {@code true}.
	 * @return {@code true} if the effect is instant.
	 */
	@Override
	public boolean isInstant()
	{
		return true;
	}
	
	/**
	 * This method is called when the effect begins.<br>
	 * It applies all skills associated with this effect to the targets.
	 * @param effector The {@code Creature} that triggers the effect.
	 * @param effected The {@code Creature} that receives the effect.
	 * @param skill The {@code Skill} that initiated the effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		for (SkillHolder holder : _skills)
		{
			final Skill appliedSkill = holder.getSkill();
			if (appliedSkill != null)
			{
				appliedSkill.applyEffects(effector, effected);
			}
		}
	}
}
