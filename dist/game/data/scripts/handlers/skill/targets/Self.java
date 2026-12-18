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
package handlers.skill.targets;

import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.zone.ZoneId;
import org.l2jmobius.gameserver.handler.ITargetTypeHandler;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.targets.TargetType;
import org.l2jmobius.gameserver.network.SystemMessageId;

/**
 * This handler is used to target the caster of a skill.<br>
 * It allows a {@code Skill} to be applied directly to the player who initiated it.
 * @author Nik
 */
public class Self implements ITargetTypeHandler
{
	/**
	 * Retrieves the target type associated with this handler.<br>
	 * This method returns the {@code TargetType.SELF} value.
	 * @return The {@code TargetType} enum constant for self-targeting.
	 */
	@Override
	public Enum<TargetType> getTargetType()
	{
		return TargetType.SELF;
	}
	
	/**
	 * Determines the target for a skill when targeting oneself.<br>
	 * It checks if the action is allowed in peace zones.<br>
	 * Returns {@code null} if the skill is blocked by zone rules.
	 * @param creature The creature attempting to use the skill.
	 * @param selectedTarget The object currently selected by the user.
	 * @param skill The skill being executed.
	 * @param forceUse Whether to force the skill usage regardless of conditions.
	 * @param dontMove Whether to prevent the creature from moving during the action.
	 * @param sendMessage Whether to send a system message to the player if blocked.
	 * @return The {@code Creature} object as the target, or {@code null} if invalid.
	 */
	@Override
	public WorldObject getTarget(Creature creature, WorldObject selectedTarget, Skill skill, boolean forceUse, boolean dontMove, boolean sendMessage)
	{
		if (creature.isInsideZone(ZoneId.PEACE) && skill.hasNegativeEffect())
		{
			if (sendMessage)
			{
				creature.sendPacket(SystemMessageId.YOU_MAY_NOT_ATTACK_THIS_TARGET_IN_A_PEACEFUL_ZONE);
			}
			
			return null;
		}
		
		return creature;
	}
}
