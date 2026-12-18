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
import org.l2jmobius.gameserver.mechanics.effects.EffectType;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class provides the base implementation for buff effects in the game.<br>
 * It handles how status effects are applied to a {@code Creature}.
 * @author mkizub
 */
public class Buff extends AbstractEffect
{
	/**
	 * Creates a new {@code Buff} effect.<br>
	 * This constructor initializes the buff with specific conditions and stat sets.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public Buff(StatSet params)
	{
	}
	
	/**
	 * Returns the type of this effect.<br>
	 * This method identifies the effect as a {@code BUFF}.
	 * @return The {@code EffectType} associated with this buff.
	 */
	@Override
	public EffectType getEffectType()
	{
		return EffectType.BUFF;
	}
	
	/**
	 * Determines if the effect should trigger based on the action time.<br>
	 * This method checks if the {@code Skill} is a passive or toggle type.
	 * @param effector The creature performing the action.
	 * @param effected The creature receiving the effect.
	 * @param skill The {@code Skill} being executed.
	 * @param item The {@code Item} used in the action, if any.
	 * @return {@code true} if the skill is passive or toggle, otherwise {@code false}.
	 */
	@Override
	public boolean onActionTime(Creature effector, Creature effected, Skill skill, Item item)
	{
		return skill.isPassive() || skill.isToggle();
	}
}
