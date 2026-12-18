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
package handlers.skill.conditions;

import java.util.List;

import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.zone.ZoneType;
import org.l2jmobius.gameserver.managers.ZoneManager;
import org.l2jmobius.gameserver.mechanics.skill.ISkillCondition;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * Checks if a {@code Creature} is currently located within any zone of a list.<br>
 * This condition ensures that a {@code Skill} can only be executed inside one of the required areas.
 * @author Mobius
 */
public class OpInZoneListSkillCondition implements ISkillCondition
{
	private final List<Integer> _zoneIds;
	private final boolean _isWithin;
	
	/**
	 * Creates a new condition to check if an action occurs in one of several zones.<br>
	 * This constructor extracts the required zone IDs from the provided data set.
	 * @param params The {@code StatSet} containing the configuration values.
	 */
	public OpInZoneListSkillCondition(StatSet params)
	{
		_zoneIds = params.getList("zoneIds", Integer.class);
		_isWithin = params.getBoolean("isWithin", true);
	}
	
	/**
	 * Checks if the {@code caster} is currently inside one of the required zones.<br>
	 * This method validates the location requirement for a skill.
	 * @param caster The creature attempting to use the skill.
	 * @param skill The skill being cast.
	 * @param target The object targeted by the skill.
	 * @return {@code true} if the caster is in one of the required zones, {@code false} otherwise.
	 */
	@Override
	public boolean canUse(Creature caster, Skill skill, WorldObject target)
	{
		if (_zoneIds == null)
		{
			return false;
		}
		
		for (Integer zoneId : _zoneIds)
		{
			final ZoneType zone = ZoneManager.getInstance().getZoneById(zoneId);
			if ((zone != null) && zone.isCharacterInZone(caster))
			{
				return _isWithin;
			}
		}
		
		return !_isWithin;
	}
}
