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
 * This class handles the {@code VitalityPointUp} skill effect.<br>
 * It manages the logic for increasing a creature's vitality points.
 * @author Adry_85
 */
public class VitalityPointUp extends AbstractEffect
{
	private final float _value;
	
	/**
	 * Creates a new {@code VitalityPointUp} effect.<br>
	 * This constructor initializes the effect with specific conditions and stat sets.<br>
	 * It also retrieves the float value from the {@code params} set.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public VitalityPointUp(StatSet params)
	{
		_value = params.getFloat("value", 0);
	}
	
	/**
	 * Checks if this effect is applied instantly.<br>
	 * This method returns {@code true} for this specific effect.
	 * @return {@code true} if the effect is instant, otherwise {@code false}.
	 */
	@Override
	public boolean isInstant()
	{
		return true;
	}
	
	/**
	 * This method is called when the effect begins.<br>
	 * It updates the vitality points of a {@code Player}.<br>
	 * The update occurs only if the {@code effected} creature is a player.
	 * @param effector The creature that triggered the effect.
	 * @param effected The creature receiving the effect.
	 * @param skill The skill used to apply this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if ((effected != null) && effected.isPlayer())
		{
			final Player player = effected.asPlayer();
			player.updateVitalityPoints(_value, false, false);
			player.updateUserInfo();
		}
	}
}
