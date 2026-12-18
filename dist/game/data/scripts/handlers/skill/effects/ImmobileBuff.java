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
import org.l2jmobius.gameserver.mechanics.effects.EffectType;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the {@code Immobile} buff effect.<br>
 * It prevents a {@code Creature} from moving while the effect is active.
 * @author mkizub
 */
public class ImmobileBuff extends Buff
{
	/**
	 * Creates a new instance of an {@code ImmobileBuff}.<br>
	 * This constructor initializes the buff with specific conditions and stats.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public ImmobileBuff(StatSet params)
	{
		super(params);
	}
	
	/**
	 * Returns the type of effect associated with this buff.<br>
	 * This method identifies whether the effect is a buff or a debuff.
	 * @return the {@code EffectType} of this instance.
	 */
	@Override
	public EffectType getEffectType()
	{
		return EffectType.BUFF;
	}
	
	/**
	 * This method is called when the buff effect ends.<br>
	 * It removes the immobilization status from the target creature.
	 * @param effector The {@code Creature} that cast the skill.
	 * @param effected The {@code Creature} receiving the effect.
	 * @param skill The {@code Skill} used to apply the buff.
	 */
	@Override
	public void onExit(Creature effector, Creature effected, Skill skill)
	{
		effected.setImmobilized(false);
	}
	
	/**
	 * This method is called when the buff starts.<br>
	 * It sets the {@code effected} creature to an immobilized state.
	 * @param effector The creature that cast the skill.
	 * @param effected The creature receiving the effect.
	 * @param skill The {@code Skill} used to apply this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void onStart(Creature effector, Creature effected, Skill skill, Item item)
	{
		effected.setImmobilized(true);
	}
}
