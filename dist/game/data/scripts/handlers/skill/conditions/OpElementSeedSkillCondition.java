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
package handlers.skill.conditions;

import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.skill.ISkillCondition;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.enums.Element;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * Checks the caster's elemental seeds before an elemental skill is used.<br>
 * With an {@code element} parameter the caster needs that many seeds of the element.<br>
 * Without one the caster needs seeds of that many distinct elements.
 * @author Mobius
 */
public class OpElementSeedSkillCondition implements ISkillCondition
{
	private final Element _element;
	private final int _amount;
	
	/**
	 * Creates a new {@code OpElementSeedSkillCondition}.<br>
	 * This constructor initializes the condition using the provided parameters.
	 * @param params The {@code StatSet} containing the configuration values for this condition.
	 */
	public OpElementSeedSkillCondition(StatSet params)
	{
		final String element = params.getString("element", null);
		_element = element == null ? null : Enum.valueOf(Element.class, element);
		_amount = params.getInt("amount", 1);
	}
	
	/**
	 * Checks if the caster owns the required elemental seeds.<br>
	 * This method reads the seed counts from the casting {@code Player}.
	 * @param caster The creature attempting to cast the skill.
	 * @param skill The skill being used.
	 * @param target The object being targeted by the skill.
	 * @return {@code true} if the condition is met, otherwise {@code false}.
	 */
	@Override
	public boolean canUse(Creature caster, Skill skill, WorldObject target)
	{
		if (!caster.isPlayer())
		{
			return false;
		}
		
		final Player player = caster.asPlayer();
		if (_element != null)
		{
			return player.getElementSeedCount(_element) >= _amount;
		}
		
		// Every seed counts, two seeds of the same element are two forces.
		int count = 0;
		for (Element element : Element.values())
		{
			count += player.getElementSeedCount(element);
		}
		
		return count >= _amount;
	}
}
