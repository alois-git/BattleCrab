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
 * Handles any friendly selected target.<br>
 * This includes dead targets and doors.<br>
 * It cannot be used with a {@code force} action.
 * @author Nik
 */
public class EnemyNot implements ITargetTypeHandler
{
	/**
	 * Retrieves the specific {@code TargetType} for this handler.<br>
	 * This method identifies which target category is being handled.
	 * @return The {@code TargetType} enum value associated with this class.
	 */
	@Override
	public Enum<TargetType> getTargetType()
	{
		return TargetType.ENEMY_NOT;
	}
	
	/**
	 * Determines the valid target for a specific skill.<br>
	 * It checks if the selected object is a creature and reachable by the user.<br>
	 * The method validates distance, line of sight, and movement constraints.
	 * @param creature The {@code Creature} performing the action.
	 * @param selectedTarget The {@code WorldObject} currently targeted by the player.
	 * @param skill The {@code Skill} being cast.
	 * @param forceUse Whether to ignore certain target restrictions.
	 * @param dontMove If {@code true}, prevents the character from moving toward the target.
	 * @param sendMessage If {@code true}, sends a system message to the player on failure.
	 * @return The valid {@code WorldObject} if successful, or {@code null} otherwise.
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
			return null;
		}
		
		final Creature target = selectedTarget.asCreature();
		
		// You can always target yourself.
		if (creature == target)
		{
			return target;
		}
		
		if (!target.isAutoAttackable(creature))
		{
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
			if ((isFlyType) && !GeoEngine.getInstance().canMoveToTarget(creature.getX(), creature.getY(), creature.getZ(), target.getX(), target.getY(), target.getZ(), creature.getInstanceWorld()))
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
		
		if (sendMessage)
		{
			creature.sendPacket(SystemMessageId.INVALID_TARGET);
		}
		
		return null;
	}
}
