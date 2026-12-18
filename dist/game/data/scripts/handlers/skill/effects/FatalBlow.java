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
import org.l2jmobius.gameserver.entity.item.enums.ShotType;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.effects.EffectType;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.stats.Formulas;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the {@code FatalBlow} skill effect.<br>
 * It manages the logic for applying fatal damage to a target creature.
 * @author Adry_85
 */
public class FatalBlow extends AbstractEffect
{
	/**
	 * Creates a new instance of the {@code FatalBlow} effect.<br>
	 * This constructor initializes the effect with specific conditions and statistics.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public FatalBlow(StatSet params)
	{
	}
	
	/**
	 * Determines if the effect successfully hits the target.<br>
	 * It checks if the attack bypasses evasion and meets the success rate requirements.
	 * @param effector The creature performing the action.
	 * @param effected The creature receiving the action.
	 * @param skill The {@code Skill} being used.
	 * @return {@code true} if the hit is successful, {@code false} otherwise.
	 */
	@Override
	public boolean calcSuccess(Creature effector, Creature effected, Skill skill)
	{
		return !Formulas.calcPhysicalSkillEvasion(effector, effected, skill) && Formulas.calcBlowSuccess(effector, effected, skill);
	}
	
	/**
	 * Retrieves the category of this effect.<br>
	 * This method identifies how the effect interacts with the game world.
	 * @return The {@code EffectType} associated with this instance.
	 */
	@Override
	public EffectType getEffectType()
	{
		return EffectType.PHYSICAL_ATTACK;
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
	 * This method handles the logic when a fatal blow effect begins.<br>
	 * It calculates damage based on various factors like soul shots and critical hits.<br>
	 * The damage is then applied to the target creature.<br>
	 * It also manages attack breaks and damage notifications.
	 * @param effector The {@code Creature} performing the action.
	 * @param effected The {@code Creature} receiving the effect.
	 * @param skill The {@code Skill} being used to trigger the effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (effector.isAlikeDead())
		{
			return;
		}
		
		final boolean ss = skill.useSoulShot() && effector.isChargedShot(ShotType.SOULSHOTS);
		final byte shld = Formulas.calcShldUse(effector, effected, skill);
		double damage = Formulas.calcBlowDamage(effector, effected, skill, shld, ss);
		
		final boolean crit = Formulas.calcCrit(effector, effected, skill);
		if (crit)
		{
			damage *= 2;
		}
		
		effected.reduceCurrentHp(damage, effector, skill);
		effected.notifyDamageReceived(damage, effector, skill, crit, false);
		
		// Manage attack or cast break of the target (calculating rate, sending message...)
		if (!effected.isRaid() && Formulas.calcAtkBreak(effected, damage))
		{
			effected.breakAttack();
			effected.breakCast();
		}
		
		if (effector.isPlayer())
		{
			final Player activePlayer = effector.asPlayer();
			activePlayer.sendDamageMessage(effected, (int) damage, false, true, false);
		}
		
		// Check if damage should be reflected.
		Formulas.calcDamageReflected(effector, effected, skill, true);
	}
}
