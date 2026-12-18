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
import org.l2jmobius.gameserver.entity.actor.enums.creature.Race;
import org.l2jmobius.gameserver.mechanics.skill.ISkillCondition;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * Checks if the target of a {@code Skill} belongs to a specific {@code Race}.<br>
 * This condition ensures that a skill can only be cast on creatures of the correct type.
 * @author UnAfraid
 */
public class TargetRaceSkillCondition implements ISkillCondition
{
	private final Race _race;
	
	/**
	 * Creates a new condition to check the race of a target.<br>
	 * This constructor extracts the required race from a {@code StatSet}.
	 * @param params The {@code StatSet} containing the "race" enum value.
	 */
	public TargetRaceSkillCondition(StatSet params)
	{
		_race = params.getEnum("race", Race.class);
	}
	
	/**
	 * Checks if the skill can be used on a specific target.<br>
	 * It verifies that the target is a {@code Creature}.<br>
	 * It also checks if the target belongs to the required race.
	 * @param caster The creature casting the skill.
	 * @param skill The skill being attempted.
	 * @param target The object being targeted.
	 * @return {@code true} if all conditions are met, otherwise {@code false}.
	 */
	@Override
	public boolean canUse(Creature caster, Skill skill, WorldObject target)
	{
		if ((target == null) || !target.isCreature())
		{
			return false;
		}
		
		final Creature targetCreature = target.asCreature();
		return targetCreature.getRace() == _race;
	}
}
