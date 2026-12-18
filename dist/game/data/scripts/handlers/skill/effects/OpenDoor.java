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
import org.l2jmobius.gameserver.entity.actor.instance.Door;
import org.l2jmobius.gameserver.entity.instancezone.Instance;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.managers.InstanceManager;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the logic for the {@code OpenDoor} skill effect.<br>
 * It allows a player to interact with and open a {@code Door} object in the game world.
 * @author Adry_85, Skache
 */
public class OpenDoor extends AbstractEffect
{
	private final int[] _chances;
	private final boolean _isItem;
	
	/**
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public OpenDoor(StatSet params)
	{
		final String[] chances = params.getString("chance", "0").split(";");
		_chances = new int[chances.length];
		for (int i = 0; i < chances.length; i++)
		{
			_chances[i] = Integer.parseInt(chances[i]);
		}
		
		_isItem = params.getBoolean("isItem", false);
	}
	
	/**
	 * Checks if the effect occurs immediately.<br>
	 * This method always returns {@code true}.
	 * @return {@code true} if the effect is instant.
	 */
	@Override
	public boolean isInstant()
	{
		return true;
	}
	
	/**
	 * This method handles the logic when an effect starts.<br>
	 * It checks if the target is a {@code Door}.<br>
	 * It attempts to open the door based on a random chance.<br>
	 * If the action fails, it sends a failure message to the effector.
	 * @param effector The creature who triggered the skill.
	 * @param effected The creature or object being affected by the skill.
	 * @param skill The {@code Skill} that triggered this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (!effected.isDoor())
		{
			return;
		}
		
		Door door = effected.asDoor();
		
		// Check if door in the different instance
		final int effectorInstanceId = effector.getInstanceId();
		if (effectorInstanceId != door.getInstanceId())
		{
			// Search for the instance
			final Instance inst = InstanceManager.getInstance().getInstance(effectorInstanceId);
			if (inst == null)
			{
				// Instance not found
				return;
			}
			
			final Door instanceDoor = inst.getDoor(door.getId());
			if (instanceDoor != null)
			{
				// Door found
				door = instanceDoor;
			}
			
			// Checking instance again
			if (effectorInstanceId != door.getInstanceId())
			{
				return;
			}
		}
		
		if ((!door.isOpenableBySkill() && !_isItem))
		{
			effector.sendPacket(SystemMessageId.THIS_DOOR_CANNOT_BE_UNLOCKED);
			return;
		}
		
		// A key opens its own door regardless of the door level, otherwise the door level picks the chance.
		int chance = _chances[0];
		if (!_isItem)
		{
			final int doorLevel = door.getLevel();
			if ((doorLevel < 1) || (doorLevel > _chances.length))
			{
				effector.sendPacket(SystemMessageId.THIS_DOOR_CANNOT_BE_UNLOCKED);
				return;
			}
			
			chance = _chances[doorLevel - 1];
		}
		
		if ((Rnd.get(100) < chance) && !door.isOpen())
		{
			door.openMe();
		}
		else
		{
			effector.sendPacket(SystemMessageId.YOU_HAVE_FAILED_TO_UNLOCK_THE_DOOR);
		}
	}
}
