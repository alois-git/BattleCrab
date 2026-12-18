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

import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class provides the implementation for a static damage effect.<br>
 * It applies a fixed amount of damage to a target when triggered by a {@code Skill}.
 * @author Adry_85
 */
public class StaticDamage extends AbstractEffect
{
	private final int _power;
	
	/**
	 * Creates a new {@code StaticDamage} effect.<br>
	 * This constructor initializes the damage properties using provided conditions and stats.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public StaticDamage(StatSet params)
	{
		_power = params.getInt("power", 0);
	}
	
	/**
	 * Checks if the effect occurs instantly.<br>
	 * This method always returns {@code true}.
	 * @return {@code true} if the effect is instant.
	 */
	@Override
	public boolean isInstant()
	{
		return true;
	}
	
	/**
	 * This method is called when the effect starts.<br>
	 * It applies damage to the target creature.<br>
	 * The damage is only applied if the {@code effector} is alive.
	 * @param effector The creature that triggered the effect.
	 * @param effected The creature receiving the effect.
	 * @param skill The {@code Skill} used to trigger this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (effector.isAlikeDead())
		{
			return;
		}
		
		effected.reduceCurrentHp(_power, effector, skill);
		effected.notifyDamageReceived(_power, effector, skill, false, false);
		if (effector.isPlayer())
		{
			effector.sendDamageMessage(effected, _power, false, false, false);
		}
	}
}
