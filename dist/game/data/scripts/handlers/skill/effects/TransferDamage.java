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
 * This class implements the {@code TransferDamage} effect.<br>
 * It handles the logic for transferring damage between entities during a skill execution.
 * @author UnAfraid
 */
public class TransferDamage extends AbstractEffect
{
	/**
	 * Creates a new {@code TransferDamage} effect.<br>
	 * This constructor initializes the damage transfer logic with specific conditions and stats.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public TransferDamage(StatSet params)
	{
	}
	
	/**
	 * This method is called when the effect ends.<br>
	 * It clears the transfer damage target if the affected creature is playable and the effector is a player.
	 * @param effector The {@code Creature} who initiated the effect.
	 * @param effected The {@code Creature} who received the effect.
	 * @param skill The {@code Skill} that triggered this effect.
	 */
	@Override
	public void onExit(Creature effector, Creature effected, Skill skill)
	{
		if (effected.isPlayable() && effector.isPlayer())
		{
			effected.asPlayable().setTransferDamageTo(null);
		}
	}
	
	/**
	 * This method is called when the effect starts.<br>
	 * It checks if the {@code effected} creature is playable and the {@code effector} is a player.<br>
	 * If both conditions are met, it sets the transfer damage target for the {@code effected} creature.
	 * @param effector The creature that initiated the effect.
	 * @param effected The creature receiving the effect.
	 * @param skill The {@code Skill} used to trigger this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void onStart(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (effected.isPlayable() && effector.isPlayer())
		{
			effected.asPlayable().setTransferDamageTo(effector.asPlayer());
		}
	}
}
