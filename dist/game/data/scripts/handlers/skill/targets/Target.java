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
import org.l2jmobius.gameserver.geoengine.GeoEngine;
import org.l2jmobius.gameserver.handler.ITargetTypeHandler;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.targets.TargetType;
import org.l2jmobius.gameserver.network.SystemMessageId;

/**
 * This class handles skill targets for any selected entity.<br>
 * It supports friendly targets, enemies, dead entities, and doors when forced use is active.
 * @author Nik
 */
public class Target implements ITargetTypeHandler
{
	/**
	 * Retrieves the target type associated with this object.<br>
	 * This method returns the {@code TARGET} value from the {@code TargetType} enum.
	 * @return The {@code TargetType} of this handler.
	 */
	@Override
	public Enum<TargetType> getTargetType()
	{
		return TargetType.TARGET;
	}
	
	/**
	 * Determines the valid {@code WorldObject} for a skill based on several conditions.<br>
	 * It validates if the target is a creature, within range, and visible by the caster.
	 * @param creature The {@code Creature} attempting to use the skill.
	 * @param selectedTarget The {@code WorldObject} currently targeted by the user.
	 * @param skill The {@code Skill} being executed.
	 * @param forceUse Whether to ignore certain target restrictions.
	 * @param dontMove If {@code true}, prevents moving toward the target to reach cast range.
	 * @param sendMessage Whether to send a system message if the target is invalid.
	 * @return The validated {@code WorldObject} or {@code null} if the target is invalid.
	 */
	@Override
	public WorldObject getTarget(Creature creature, WorldObject selectedTarget, Skill skill, boolean forceUse, boolean dontMove, boolean sendMessage)
	{
		if (selectedTarget == null)
		{
			return null;
		}
		
		if (!selectedTarget.isCreature())
		{
			if (sendMessage)
			{
				creature.sendPacket(SystemMessageId.INVALID_TARGET);
			}
			
			return null;
		}
		
		final Creature target = selectedTarget.asCreature();
		
		// You can always target yourself.
		if (creature == target)
		{
			return target;
		}
		
		// You cannot target dead creatures, the body skills declare their own target type.
		if (target.isDead() && !skill.isStayAfterDeath())
		{
			if (sendMessage)
			{
				creature.sendPacket(SystemMessageId.INVALID_TARGET);
			}
			
			return null;
		}
		
		// Check for cast range if character cannot move. TODO: char will start follow until within castrange, but if his moving is blocked by geodata, this msg will be sent.
		if (dontMove && (creature.calculateDistance2D(target) > skill.getCastRange()))
		{
			if (sendMessage)
			{
				creature.sendPacket(SystemMessageId.THE_DISTANCE_IS_TOO_FAR_AND_SO_THE_CASTING_HAS_BEEN_STOPPED);
			}
			
			return null;
		}
		
		final boolean isFlyType = skill.isFlyType();
		if (isFlyType && !GeoEngine.getInstance().canMoveToTarget(creature.getX(), creature.getY(), creature.getZ(), target.getX(), target.getY(), target.getZ(), creature.getInstanceWorld()))
		{
			if (sendMessage)
			{
				creature.sendMessage("The target is located where you cannot charge.");
			}
			
			return null;
		}
		
		// Geodata check when character is within range.
		if (!GeoEngine.getInstance().canSeeTarget(creature, target) || (isFlyType && !GeoEngine.getInstance().canMoveToTarget(creature, target)))
		{
			if (sendMessage)
			{
				creature.sendPacket(SystemMessageId.CANNOT_SEE_TARGET);
			}
			
			return null;
		}
		
		return target;
	}
}
