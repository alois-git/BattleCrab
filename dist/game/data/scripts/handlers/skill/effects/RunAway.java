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

import org.l2jmobius.commons.util.Rnd;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.geoengine.GeoEngine;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.SkillCaster;
import org.l2jmobius.gameserver.util.LocationUtil;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the logic for the {@code RunAway} skill effect.<br>
 * It manages how creatures react when triggered by this specific mechanic.
 * @author Zoey76
 */
public class RunAway extends AbstractEffect
{
	private static final int FEAR_RANGE = 500;
	
	private final int _power;
	
	/**
	 * Creates a new {@code RunAway} effect instance.<br>
	 * This constructor initializes the effect with specific conditions and statistics.<br>
	 * It extracts the power value from the provided parameters.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public RunAway(StatSet params)
	{
		_power = params.getInt("power", 0);
	}
	
	/**
	 * Checks if the effect is applied instantly.<br>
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
	 * It checks if the {@code effected} creature can be affected.<br>
	 * It determines if the effect triggers based on a random chance.<br>
	 * If triggered, it may interrupt the target's cast and make it flee.
	 * @param effector The creature that caused the effect.
	 * @param effected The creature receiving the effect.
	 * @param skill The {@code Skill} used to trigger this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (!effected.isAttackable())
		{
			return;
		}
		
		if (Rnd.get(100) > _power)
		{
			return;
		}
		
		if (effected.isCastingNow(SkillCaster::canAbortCast))
		{
			effected.abortCast();
		}
		
		fearAction(effector, effected);
	}
	
	/**
	 * This method handles the movement logic for a creature under the fear effect.<br>
	 * It calculates a destination based on the distance and angle between two creatures.<br>
	 * The {@code effected} creature is then commanded to move toward that location.
	 * @param effector The creature causing the fear effect.
	 * @param effected The creature currently affected by the fear.
	 */
	private void fearAction(Creature effector, Creature effected)
	{
		final double radians = Math.toRadians((effector != null) ? LocationUtil.calculateAngleFrom(effector, effected) : LocationUtil.convertHeadingToDegree(effected.getHeading()));
		
		final int posX = (int) (effected.getX() + (FEAR_RANGE * Math.cos(radians)));
		final int posY = (int) (effected.getY() + (FEAR_RANGE * Math.sin(radians)));
		final int posZ = effected.getZ();
		
		final Location destination = GeoEngine.getInstance().getValidLocation(effected.getX(), effected.getY(), effected.getZ(), posX, posY, posZ, effected.getInstanceWorld());
		effected.getAI().setIntentionMoveTo(destination);
	}
}
