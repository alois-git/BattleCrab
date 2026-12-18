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
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the {@code CrystalGradeModify} skill effect.<br>
 * It manages the logic for modifying crystal grades during gameplay.
 * @author Zoey76
 */
public class CrystalGradeModify extends AbstractEffect
{
	private final int _grade;
	
	/**
	 * Initializes a new {@code CrystalGradeModify} effect.<br>
	 * This constructor sets up the conditions and stat sets for the effect.<br>
	 * It also extracts the grade value from the parameters.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public CrystalGradeModify(StatSet params)
	{
		_grade = params.getInt("grade", 0);
	}
	
	/**
	 * Checks if the effect can be applied to a target.<br>
	 * This method returns {@code true} only if the target is a {@code Player}.
	 * @param effector The creature performing the action.
	 * @param effected The creature receiving the effect.
	 * @param skill The skill being used.
	 * @return {@code true} if the target is a player, otherwise {@code false}.
	 */
	@Override
	public boolean canStart(Creature effector, Creature effected, Skill skill)
	{
		return effected.isPlayer();
	}
	
	/**
	 * This method is called when the effect ends.<br>
	 * It resets the expertise penalty bonus for the player.<br>
	 * The {@code effected} creature must be cast to a {@code Player}.
	 * @param effector The creature that cast the skill.
	 * @param effected The creature that received the effect.
	 * @param skill The skill used to apply the effect.
	 */
	@Override
	public void onExit(Creature effector, Creature effected, Skill skill)
	{
		final Player player = effected.asPlayer();
		if (player != null)
		{
			player.setExpertisePenaltyBonus(0);
		}
	}
	
	/**
	 * This method is called when the effect begins.<br>
	 * It applies a penalty bonus to the player's expertise.
	 * @param effector The creature that triggers the effect.
	 * @param effected The creature that receives the effect.
	 * @param skill The skill used to trigger the effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void onStart(Creature effector, Creature effected, Skill skill, Item item)
	{
		effected.asPlayer().setExpertisePenaltyBonus(_grade);
	}
}
