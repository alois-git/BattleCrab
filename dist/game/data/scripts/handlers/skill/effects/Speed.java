/*
 * This file is part of the L2J Mobius project.
 * 
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 * 
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU
 * General Public License for more details.
 * 
 * You should have received a copy of the GNU General Public License
 * along with this program. If not, see <http://www.gnu.org/licenses/>.
 */
package handlers.skill.effects;

import java.util.List;

import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.item.type.WeaponType;
import org.l2jmobius.gameserver.mechanics.conditions.ConditionUsingItemType;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.enums.StatModifierType;
import org.l2jmobius.gameserver.mechanics.stats.Stat;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * Handles the application of speed modifiers to a {@code Creature}.<br>
 * This effect adjusts movement and action speeds based on specific skill mechanics.
 * @author Sdw
 */
public class Speed extends AbstractEffect
{
	private final double _amount;
	private final StatModifierType _mode;
	private ConditionUsingItemType _condition;
	
	/**
	 * Creates a new {@code Speed} effect using the provided parameters.<br>
	 * This constructor initializes the amount, mode, and weapon type conditions.
	 * @param params The {@code StatSet} containing all configuration values.
	 */
	public Speed(StatSet params)
	{
		_amount = params.getDouble("amount", 0);
		_mode = params.getEnum("mode", StatModifierType.class, StatModifierType.DIFF);
		
		int weaponTypesMask = 0;
		final List<String> weaponTypes = params.getList("weaponType", String.class);
		if (weaponTypes != null)
		{
			for (String weaponType : weaponTypes)
			{
				try
				{
					weaponTypesMask |= WeaponType.valueOf(weaponType).mask();
				}
				catch (IllegalArgumentException e)
				{
					final IllegalArgumentException exception = new IllegalArgumentException("weaponType should contain WeaponType enum value but found " + weaponType);
					exception.addSuppressed(e);
					throw exception;
				}
			}
		}
		
		if (weaponTypesMask != 0)
		{
			_condition = new ConditionUsingItemType(weaponTypesMask);
		}
	}
	
	/**
	 * Applies a speed modification to the target creature.<br>
	 * This method checks if the effect conditions are met before updating stats.<br>
	 * It adjusts various movement speeds based on the defined mode and amount.
	 * @param effected The {@code Creature} receiving the speed change.
	 * @param skill The {@code Skill} that triggered this effect.
	 */
	@Override
	public void pump(Creature effected, Skill skill)
	{
		if ((_condition == null) || _condition.test(effected, effected, skill))
		{
			switch (_mode)
			{
				case DIFF:
				{
					effected.getStat().mergeAdd(Stat.MOVE_SPEED, _amount);
					break;
				}
				case PER:
				{
					effected.getStat().mergeMul(Stat.MOVE_SPEED, (_amount / 100) + 1);
					break;
				}
			}
		}
	}
}
