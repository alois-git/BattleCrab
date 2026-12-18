/*
 * Copyright (c) 2013 L2jMobius
 * 
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 * 
 * The above copyright notice and this permission notice shall be
 * included in all copies or substantial portions of the Software.
 * 
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
 * WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
 * IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
 */
package handlers.skill.effects;

import org.l2jmobius.commons.util.Rnd;
import org.l2jmobius.gameserver.config.custom.ClassBalanceConfig;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.item.Weapon;
import org.l2jmobius.gameserver.entity.item.enums.ShotType;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.entity.item.type.WeaponType;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.effects.EffectType;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.stats.BaseStat;
import org.l2jmobius.gameserver.mechanics.stats.Formulas;
import org.l2jmobius.gameserver.mechanics.stats.Stat;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the logic for energy attack effects.<br>
 * It calculates and applies damage based on the {@code EnergyAttack} mechanic.
 * @author NosBit, Mobius
 */
public class EnergyDamage extends AbstractEffect
{
	private final double _power;
	private final int _criticalChance;
	private final boolean _ignoreShieldDefence;
	
	/**
	 * Creates a new {@code EnergyDamage} effect.<br>
	 * This constructor initializes the power, critical chance, and shield defense settings.<br>
	 * It uses the provided parameters to set up the internal variables.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public EnergyDamage(StatSet params)
	{
		_power = params.getDouble("power", 0);
		_criticalChance = params.getInt("criticalChance", 0);
		_ignoreShieldDefence = params.getBoolean("ignoreShieldDefence", false);
	}
	
	/**
	 * Determines if the effect successfully hits the target.<br>
	 * This method checks if the {@code effector} succeeds in hitting the {@code effected} creature.<br>
	 * It returns {@code true} if the attack is not evaded.
	 * @param effector The creature performing the action.
	 * @param effected The creature receiving the action.
	 * @param skill The skill being used for the calculation.
	 * @return {@code true} if the hit is successful, {@code false} otherwise.
	 */
	@Override
	public boolean calcSuccess(Creature effector, Creature effected, Skill skill)
	{
		// TODO: Verify this on retail
		return !Formulas.calcPhysicalSkillEvasion(effector, effected, skill);
	}
	
	/**
	 * Retrieves the category of this effect.<br>
	 * This method returns the {@code EffectType} associated with the damage.
	 * @return The {@code EffectType} for this specific effect.
	 */
	@Override
	public EffectType getEffectType()
	{
		return EffectType.PHYSICAL_ATTACK;
	}
	
	/**
	 * Checks if this effect is triggered instantly.<br>
	 * This method always returns {@code true}.
	 * @return {@code true} if the effect is instant.
	 */
	@Override
	public boolean isInstant()
	{
		return true;
	}
	
	/**
	 * Calculates and applies energy damage when the effect starts.<br>
	 * This method determines the final damage based on attacker stats, weapon types, and defense multipliers.<br>
	 * It handles special mechanics like Soul Shot, energy charges, and critical hits.<br>
	 * If the calculated damage is positive, it reduces the target's health and sends a damage message.
	 * @param effector The creature performing the action.
	 * @param effected The creature receiving the effect.
	 * @param skill The skill being used to trigger the effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		final Player attacker = effector.isPlayer() ? effector.asPlayer() : null;
		if (attacker == null)
		{
			return;
		}
		
		double attack = attacker.getPAtk(effected);
		double defence = effected.getPDef(attacker);
		if (!_ignoreShieldDefence)
		{
			final byte shield = Formulas.calcShldUse(attacker, effected, skill, true);
			switch (shield)
			{
				case Formulas.SHIELD_DEFENSE_FAILED:
				{
					break;
				}
				case Formulas.SHIELD_DEFENSE_SUCCEED:
				{
					defence += effected.getShldDef();
					break;
				}
				case Formulas.SHIELD_DEFENSE_PERFECT_BLOCK:
				{
					defence = -1;
					break;
				}
			}
		}
		
		double damage = 1;
		boolean critical = false;
		if (defence != -1)
		{
			final double damageMultiplier = Formulas.calcWeaponTraitBonus(attacker, effected) * Formulas.calcAttributeBonus(attacker, effected, skill) * Formulas.calcGeneralTraitBonus(attacker, effected, skill.getTraitType(), true);
			final boolean ss = skill.useSoulShot() && attacker.isChargedShot(ShotType.SOULSHOTS);
			final double ssBoost = ss ? 2 : 1.0;
			double weaponTypeBoost;
			final Weapon weapon = attacker.getActiveWeaponItem();
			if ((weapon != null) && (weapon.getItemType() == WeaponType.BOW))
			{
				weaponTypeBoost = 70;
			}
			else
			{
				weaponTypeBoost = 77;
			}
			
			// Charge count should represent the amount before casting, so we add skill consumed charges to the current charges because they are reduced before effects are called.
			final double energyChargesBoost = (((attacker.getCharges() + skill.getChargeConsumeCount()) - 1) * 0.2) + 1;
			attack += _power;
			attack *= ssBoost;
			attack *= energyChargesBoost;
			attack *= weaponTypeBoost;
			if (effected.isPlayer())
			{
				defence *= effected.getStat().getValue(Stat.PVP_PHYS_SKILL_DEF, 1.0);
			}
			
			if (effected.isPlayable())
			{
				final int playerClassId = effected.asPlayer().getPlayerClass().getId();
				defence *= attacker.isPlayable() ? ClassBalanceConfig.PVP_ENERGY_SKILL_DEFENCE_MULTIPLIERS[playerClassId] : ClassBalanceConfig.PVE_ENERGY_SKILL_DEFENCE_MULTIPLIERS[playerClassId];
			}
			
			damage = attack / defence;
			damage *= damageMultiplier;
			if (effected.isPlayer())
			{
				damage *= attacker.getStat().getValue(Stat.PVP_PHYS_SKILL_DMG, 1.0);
				damage = attacker.getStat().getValue(Stat.PHYSICAL_SKILL_POWER, damage);
			}
			
			critical = (BaseStat.STR.calcBonus(attacker) * _criticalChance) > (Rnd.nextDouble() * 100);
			if (critical)
			{
				damage *= 2;
			}
			
			if (attacker.isPlayable())
			{
				final int playerClassId = attacker.asPlayer().getPlayerClass().getId();
				damage *= effected.isPlayable() ? ClassBalanceConfig.PVP_ENERGY_SKILL_DAMAGE_MULTIPLIERS[playerClassId] : ClassBalanceConfig.PVE_ENERGY_SKILL_DAMAGE_MULTIPLIERS[playerClassId];
			}
		}
		
		if (damage > 0)
		{
			attacker.sendDamageMessage(effected, (int) damage, false, critical, false);
			effected.reduceCurrentHp(damage, attacker, skill);
			effected.notifyDamageReceived(damage, attacker, skill, critical, false);
			
			// Check if damage should be reflected
			Formulas.calcDamageReflected(attacker, effected, skill, critical);
		}
	}
}
