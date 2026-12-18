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

import java.util.List;

import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.item.type.ArmorType;
import org.l2jmobius.gameserver.entity.item.type.WeaponType;
import org.l2jmobius.gameserver.mechanics.conditions.ConditionUsingItemType;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.enums.StatModifierType;
import org.l2jmobius.gameserver.mechanics.stats.Stat;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * Applies a single stat modification carried over from the legacy func data.<br>
 * Supports flat additions and percent changes, the DIFF and PER modes of the newer chronicles, optionally gated by equipped item types.
 * @author Mobius
 */
public class StatModify extends AbstractEffect
{
	private final Stat _stat;
	private final double _amount;
	private final StatModifierType _mode;
	private ConditionUsingItemType _condition;
	
	/**
	 * Creates a new {@code StatModify} effect from the provided parameters.<br>
	 * The optional item type lists gate the bonus behind equipped weapon or armor kinds.
	 * @param params The {@code StatSet} containing the configuration values.
	 */
	public StatModify(StatSet params)
	{
		_stat = Stat.valueOfXml(params.getString("stat"));
		_mode = params.getEnum("mode", StatModifierType.class, StatModifierType.DIFF);
		_amount = params.getDouble("amount", 0);
		
		int itemTypesMask = 0;
		final List<String> weaponTypes = params.getList("weaponType", String.class);
		if (weaponTypes != null)
		{
			for (String weaponType : weaponTypes)
			{
				itemTypesMask |= WeaponType.valueOf(weaponType).mask();
			}
		}
		
		final List<String> armorTypes = params.getList("armorType", String.class);
		if (armorTypes != null)
		{
			for (String armorType : armorTypes)
			{
				itemTypesMask |= ArmorType.valueOf(armorType).mask();
			}
		}
		
		if (itemTypesMask != 0)
		{
			_condition = new ConditionUsingItemType(itemTypesMask);
		}
	}
	
	@Override
	public void pump(Creature effected, Skill skill)
	{
		if ((_condition != null) && !_condition.test(effected, effected, skill))
		{
			return;
		}
		
		switch (_mode)
		{
			case DIFF:
			{
				effected.getStat().mergeAdd(_stat, _amount);
				break;
			}
			case PER:
			{
				effected.getStat().mergeMul(_stat, (_amount / 100) + 1);
				break;
			}
			default:
			{
				break;
			}
		}
	}
}
