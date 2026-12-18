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

import org.l2jmobius.gameserver.config.PlayerConfig;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.stats.Formulas;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the {@code CpDamPercent} effect.<br>
 * It calculates and applies damage based on a percentage of the target's CP.
 * @author Zoey76, Adry_85
 */
public class CpDamPercent extends AbstractEffect
{
	private final double _power;
	
	/**
	 * Creates a new {@code CpDamPercent} effect.<br>
	 * This constructor initializes the effect with specific conditions and stat sets.<br>
	 * It also retrieves the power value from the provided parameters.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public CpDamPercent(StatSet params)
	{
		_power = params.getDouble("power", 0);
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
	 * It calculates and applies damage based on the target's current CP.<br>
	 * It also handles fake death states and potential attack breaks.
	 * @param effector The {@code Creature} that triggered the effect.
	 * @param effected The {@code Creature} receiving the effect.
	 * @param skill The {@code Skill} used to trigger this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (!effected.isPlayer())
		{
			return;
		}
		
		if (effected.isPlayer() && effected.asPlayer().isFakeDeath() && PlayerConfig.FAKE_DEATH_DAMAGE_STAND)
		{
			effected.stopFakeDeath(true);
		}
		
		final int damage = (int) ((effected.getCurrentCp() * _power) / 100);
		
		// Manage attack or cast break of the target (calculating rate, sending message)
		if (!effected.isRaid() && Formulas.calcAtkBreak(effected, damage))
		{
			effected.breakAttack();
			effected.breakCast();
		}
		
		if (damage > 0)
		{
			effected.setCurrentCp(effected.getCurrentCp() - damage);
		}
	}
}
