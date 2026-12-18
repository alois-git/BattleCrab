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
import org.l2jmobius.gameserver.mechanics.effects.EffectFlag;
import org.l2jmobius.gameserver.mechanics.effects.EffectType;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the logic for the {@code Sleep} status effect.<br>
 * It manages how a creature behaves while under this specific condition.
 * @author mkizub
 */
public class Sleep extends AbstractEffect
{
	/**
	 * Creates a new instance of the {@code Sleep} effect.<br>
	 * This constructor initializes the effect with specific conditions and statistics.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public Sleep(StatSet params)
	{
	}
	
	/**
	 * Retrieves the bitmask for this effect.<br>
	 * It returns the value associated with {@code EffectFlag.SLEEP}.
	 * @return The integer mask representing the sleep effect flag.
	 */
	@Override
	public long getEffectFlags()
	{
		return EffectFlag.SLEEP.getMask();
	}
	
	/**
	 * Retrieves the type of effect associated with this instance.<br>
	 * This method returns the {@code SLEEP} constant from the {@code EffectType} enum.
	 * @return The {@code EffectType} for this sleep effect.
	 */
	@Override
	public EffectType getEffectType()
	{
		return EffectType.SLEEP;
	}
	
	/**
	 * This method is called when the effect ends.<br>
	 * It handles logic for the {@code effected} creature after the sleep expires.<br>
	 * If the target is a player, it activates their AI intention.<br>
	 * Otherwise, it notifies the monster's AI to think of its next action.
	 * @param effector The creature that cast the skill.
	 * @param effected The creature that was affected by the skill.
	 * @param skill The {@code Skill} object used to apply this effect.
	 */
	@Override
	public void onExit(Creature effector, Creature effected, Skill skill)
	{
		if (effected.isPlayer())
		{
			effected.getAI().setIntentionActive();
		}
		else
		{
			effected.getAI().notifyActionThink();
		}
	}
	
	/**
	 * This method is called when the sleep effect begins.<br>
	 * It stops the target from attacking, casting, and moving.<br>
	 * It also notifies the AI that the creature is sleeping.
	 * @param effector The {@code Creature} who triggered the effect.
	 * @param effected The {@code Creature} who received the effect.
	 * @param skill The {@code Skill} used to apply this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void onStart(Creature effector, Creature effected, Skill skill, Item item)
	{
		effected.abortAttack();
		effected.abortCast();
		effected.stopMove(null);
		effected.getAI().notifyActionBlocked();
	}
}
