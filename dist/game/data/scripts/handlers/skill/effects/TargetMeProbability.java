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
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.stats.Formulas;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the logic for the "Target Me" probability effect.<br>
 * It determines how likely an entity is to be targeted by others based on specific mechanics.
 * @author Adry_85
 */
public class TargetMeProbability extends AbstractEffect
{
	private final int _chance;
	
	/**
	 * Creates a new {@code TargetMeProbability} effect.<br>
	 * This constructor initializes the conditions and statistics for the effect.<br>
	 * It also retrieves the success chance from the provided parameters.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public TargetMeProbability(StatSet params)
	{
		_chance = params.getInt("chance", 100);
	}
	
	/**
	 * Determines if the effect successfully triggers based on a probability.<br>
	 * It uses the {@code _chance} value to calculate the result.
	 * @param effector The creature performing the action.
	 * @param effected The creature receiving the action.
	 * @param skill The {@code Skill} being used.
	 * @return {@code true} if the effect succeeds, otherwise {@code false}.
	 */
	@Override
	public boolean calcSuccess(Creature effector, Creature effected, Skill skill)
	{
		return Formulas.calcProbability(_chance, effector, effected, skill);
	}
	
	/**
	 * Checks if the effect is triggered instantly.<br>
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
	 * It checks if the {@code effected} creature can be targeted.<br>
	 * If conditions are met, it updates the target of the {@code effected} creature to the {@code effector}.
	 * @param effector The creature performing the action.
	 * @param effected The creature receiving the effect.
	 * @param skill The skill that triggered this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (effected.isPlayable() && (effected.getTarget() != effector))
		{
			// If effector is null, then its not a player, but NPC. If it is not null, then it should check if the skill is pvp skill.
			final Player player = effector.asPlayer();
			if ((player == null) || player.checkPvpSkill(effected, skill))
			{
				// Target is different.
				effected.setTarget(player);
			}
		}
	}
}
