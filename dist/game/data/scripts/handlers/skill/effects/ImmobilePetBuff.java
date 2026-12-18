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

import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.effects.EffectType;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the {@code ImmobilePetBuff} effect.<br>
 * It prevents a pet from moving while the buff is active.
 * @author demonia
 */
public class ImmobilePetBuff extends AbstractEffect
{
	/**
	 * Creates a new {@code ImmobilePetBuff} effect.<br>
	 * This constructor initializes the buff with specific conditions and statistics.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public ImmobilePetBuff(StatSet params)
	{
	}
	
	/**
	 * Retrieves the type of effect associated with this buff.<br>
	 * This method returns a constant value from {@code EffectType}.
	 * @return The {@code EffectType} for this effect.
	 */
	@Override
	public EffectType getEffectType()
	{
		return EffectType.BUFF;
	}
	
	/**
	 * This method is called when the effect ends.<br>
	 * It removes the immobilization status from the target creature.
	 * @param effector The {@code Creature} that cast the skill.
	 * @param effected The {@code Creature} who was affected by the skill.
	 * @param skill The {@code Skill} used to apply the effect.
	 */
	@Override
	public void onExit(Creature effector, Creature effected, Skill skill)
	{
		effected.setImmobilized(false);
	}
	
	/**
	 * This method is called when the effect begins.<br>
	 * It checks if a player's summon should be immobilized.<br>
	 * If the conditions are met, it sets {@code true} for the immobilization state.
	 * @param effector The {@code Creature} who cast the skill.
	 * @param effected The {@code Creature} receiving the effect.
	 * @param skill The {@code Skill} that triggered this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void onStart(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (effected.isSummon() && effector.isPlayer() && (effected.asSummon().getOwner() == effector))
		{
			effected.setImmobilized(true);
		}
	}
}
