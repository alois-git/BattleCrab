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
import org.l2jmobius.gameserver.mechanics.effects.EffectType;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.serverpackets.SystemMessage;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class implements the {@code HpByLevel} effect.<br>
 * It calculates and applies health values based on a creature's level.
 * @author Zoey76
 */
public class HpByLevel extends AbstractEffect
{
	private final double _power;
	
	/**
	 * Creates a new {@code HpByLevel} effect.<br>
	 * This constructor initializes the effect with specific conditions and stat sets.<br>
	 * It also extracts the power value from the parameters.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public HpByLevel(StatSet params)
	{
		_power = params.getDouble("power", 0);
	}
	
	/**
	 * Retrieves the type of effect associated with this instance.<br>
	 * This method returns a constant value representing a buff.
	 * @return the {@code EffectType} of this effect.
	 */
	@Override
	public EffectType getEffectType()
	{
		return EffectType.BUFF;
	}
	
	/**
	 * Checks if the effect occurs instantly.<br>
	 * This method always returns {@code true}.
	 * @return {@code true} if the effect is instant.
	 */
	@Override
	public boolean isInstant()
	{
		return true;
	}
	
	/**
	 * This method is called when the effect starts.<br>
	 * It restores health to the {@code effector}.<br>
	 * The amount of health restored depends on the {@code _power} value.
	 * @param effector The creature receiving the health restoration.
	 * @param effected The creature who was targeted by the skill.
	 * @param skill The {@code Skill} that triggered this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (effector == null)
		{
			return;
		}
		
		// Calculation
		final double abs = _power;
		final double currentHp = effector.getCurrentHp();
		final int maxHp = effector.getMaxHp();
		final double absorb = ((currentHp + abs) > maxHp ? maxHp : (currentHp + abs));
		final int restored = (int) (absorb - currentHp);
		effector.setCurrentHp(absorb);
		
		// System message
		final SystemMessage sm = new SystemMessage(SystemMessageId.S1_HP_HAS_BEEN_RESTORED);
		sm.addInt(restored);
		effector.sendPacket(sm);
	}
}
