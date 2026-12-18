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

import org.l2jmobius.commons.util.Rnd;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.stats.Formulas;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the {@code Lethal} effect implementation.<br>
 * It defines how lethal mechanics are applied to entities within the game.
 * @author Adry_85, BazookaRpm
 */
public class Lethal extends AbstractEffect
{
	private final int _fullLethal;
	private final int _halfLethal;
	
	/**
	 * Creates a new {@code Lethal} effect.<br>
	 * This constructor initializes the effect with specific conditions and stat sets.<br>
	 * It also extracts lethal values from the provided parameters.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public Lethal(StatSet params)
	{
		_fullLethal = params.getInt("fullLethal", 0);
		_halfLethal = params.getInt("halfLethal", 0);
	}
	
	/**
	 * Checks if the effect is applied instantly.<br>
	 * This method always returns {@code true}.
	 * @return {@code true} if the effect is instant.
	 */
	@Override
	public boolean isInstant()
	{
		return true;
	}
	
	/**
	 * Handles the logic for lethal and half-kill effects when an effect starts.<br>
	 * It checks if the target can be hit by a lethal strike based on level and status.<br>
	 * The method calculates chances and applies damage or reduces health accordingly.
	 * @param effector The {@code Creature} who performed the action.
	 * @param effected The {@code Creature} who received the effect.
	 * @param skill The {@code Skill} used to trigger this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (effector.isPlayer() && !effector.getAccessLevel().canGiveDamage())
		{
			return;
		}
		
		// retail: lethal blocked if the skill's MLvl is too low vs. target
		if ((skill != null) && (skill.getMagicLevel() < (effected.getLevel() - 6)))
		{
			return;
		}
		
		if (!effected.isLethalable() || effected.isInvul())
		{
			return;
		}
		
		final double attr = Formulas.calcAttributeBonus(effector, effected, skill);
		final double trait = Formulas.calcGeneralTraitBonus(effector, effected, (skill != null) ? skill.getTraitType() : null, false);
		final double mult = Math.max(0d, attr * trait);
		
		double fullChance = Math.clamp(_fullLethal * mult, 0d, 100d);
		double halfChance = Math.clamp(_halfLethal * mult, 0d, 100d);
		
		final double roll = (Rnd.get(1000000) / 10000.0);
		
		final double thFull = fullChance;
		final double thHalfSum = Math.clamp(fullChance + halfChance, 0d, 100d);
		
		// Lethal Strike
		if (roll < thFull)
		{
			// for Players CP and HP is set to 1.
			if (effected.isPlayer())
			{
				effected.notifyDamageReceived(effected.getCurrentHp() - 1, effector, skill, true, false);
				effected.setCurrentCp(1);
				effected.setCurrentHp(1);
				effected.sendPacket(SystemMessageId.LETHAL_STRIKE);
			}
			
			// For Monsters HP is set to 1.
			else if (effected.isMonster() || effected.isSummon())
			{
				effected.notifyDamageReceived(effected.getCurrentHp() - 1, effector, skill, true, false);
				effected.setCurrentHp(1);
			}
			effector.sendPacket(SystemMessageId.YOUR_LETHAL_STRIKE_WAS_SUCCESSFUL);
			return;
		}
		
		// Half-Kill
		if (roll < thHalfSum)
		{
			// for Players CP is set to 1.
			if (effected.isPlayer())
			{
				effected.setCurrentCp(1);
				effected.sendMessage("Half-Kill!");
				effected.sendMessage("Your CP was drained because you were hit with a Half-Kill skill.");
			}
			
			// For Monsters HP is set to 50%.
			else if (effected.isMonster() || effected.isSummon())
			{
				final double currentHp = effected.getCurrentHp();
				final double newHp = currentHp * 0.5;
				effected.notifyDamageReceived(currentHp - newHp, effector, skill, true, false);
				effected.setCurrentHp(newHp);
			}
			if (effector.isPlayer())
			{
				effector.sendMessage("Half-Kill!");
			}
		}
	}
}