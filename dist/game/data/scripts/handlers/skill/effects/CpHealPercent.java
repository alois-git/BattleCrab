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
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.serverpackets.SystemMessage;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the {@code CpHealPercent} effect.<br>
 * It calculates and applies healing based on a percentage of the target's maximum CP.
 * @author UnAfraid
 */
public class CpHealPercent extends AbstractEffect
{
	private final double _power;
	
	/**
	 * Creates a new {@code CpHealPercent} effect.<br>
	 * This constructor initializes the effect with specific conditions and stat sets.<br>
	 * It also extracts the power value from the {@code params} set.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public CpHealPercent(StatSet params)
	{
		_power = params.getDouble("power", 0);
	}
	
	/**
	 * Checks if the effect happens immediately.<br>
	 * This method always returns {@code true}.
	 * @return {@code true} if the effect is instant.
	 */
	@Override
	public boolean isInstant()
	{
		return true;
	}
	
	/**
	 * This method is called when the effect begins.<br>
	 * It calculates and applies a percentage of maximum CP to the target.<br>
	 * The amount is capped to prevent overhealing.<br>
	 * A message is sent to the target showing the restored amount.
	 * @param effector The creature that triggered the effect.
	 * @param effected The creature receiving the effect.
	 * @param skill The {@code Skill} used to trigger this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if ((effected == null) || effected.isDead() || effected.isDoor())
		{
			return;
		}
		
		double amount = 0;
		final double power = _power;
		final boolean full = (power == 100.0);
		final int maxCp = effected.getMaxCp();
		amount = full ? maxCp : (maxCp * power) / 100.0;
		
		// Prevents overheal and negative amount.
		final double currentCp = effected.getCurrentCp();
		amount = Math.max(Math.min(amount, effected.getMaxRecoverableCp() - currentCp), 0);
		if (amount != 0)
		{
			effected.setCurrentCp(amount + currentCp);
		}
		
		if ((effector != null) && (effector != effected))
		{
			final SystemMessage sm = new SystemMessage(SystemMessageId.S1_RESTORES_S2_CP);
			sm.addString(effector.getName());
			sm.addInt((int) amount);
			effected.sendPacket(sm);
		}
		else
		{
			final SystemMessage sm = new SystemMessage(SystemMessageId.S1_CPS_HAVE_BEEN_RESTORED);
			sm.addInt((int) amount);
			effected.sendPacket(sm);
		}
	}
}
