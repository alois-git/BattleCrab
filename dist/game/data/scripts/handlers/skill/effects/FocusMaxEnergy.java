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
 * This class handles the {@code Focus Max Energy} skill effect.<br>
 * It manages the logic for increasing a creature's maximum energy.
 * @author Adry_85
 */
public class FocusMaxEnergy extends AbstractEffect
{
	/**
	 * Creates a new {@code FocusMaxEnergy} effect.<br>
	 * This constructor initializes the effect with specific conditions and stats.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public FocusMaxEnergy(StatSet params)
	{
	}
	
	/**
	 * Checks if the effect is applied instantly.<br>
	 * This method returns {@code true} for this specific effect.
	 * @return {@code true} if the effect happens immediately.
	 */
	@Override
	public boolean isInstant()
	{
		return true;
	}
	
	/**
	 * This method is called when the effect starts.<br>
	 * It checks if the {@code effected} creature is a {@code Player}.<br>
	 * If it is, it updates the player's charges based on their skill levels.
	 * @param effector The creature that triggered the effect.
	 * @param effected The creature receiving the effect.
	 * @param skill The skill that caused this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (effected.isPlayer())
		{
			final Skill sonicMastery = effected.getSkills().get(992);
			final Skill focusMastery = effected.getSkills().get(993);
			final int maxCharge = (sonicMastery != null) ? sonicMastery.getLevel() : (focusMastery != null) ? focusMastery.getLevel() : 0;
			if (maxCharge != 0)
			{
				final Player player = effected.asPlayer();
				final int count = maxCharge - player.getCharges();
				player.increaseCharges(count, maxCharge);
			}
		}
	}
}
