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
package ai.others.NpcBuffers;

import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;
import org.l2jmobius.gameserver.mechanics.skill.targets.AffectObject;
import org.l2jmobius.gameserver.mechanics.skill.targets.AffectScope;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class stores data related to skills used by NPCs for buffering purposes.<br>
 * It provides the necessary information for {@code SkillHolder} objects associated with NPCs.
 * @author UnAfraid
 */
public class NpcBufferSkillData
{
	private final SkillHolder _skill;
	private final int _initialDelay;
	private final int _delay;
	private final AffectScope _affectScope;
	private final AffectObject _affectObject;
	
	/**
	 * Creates a new {@code NpcBufferSkillData} instance from a {@code StatSet}.<br>
	 * This constructor initializes the skill, delays, and affect properties.
	 * @param set The {@code StatSet} containing all required configuration values.
	 */
	public NpcBufferSkillData(StatSet set)
	{
		_skill = new SkillHolder(set.getInt("id"), set.getInt("level"));
		_initialDelay = set.getInt("skillInitDelay", 0) * 1000;
		_delay = set.getInt("delay") * 1000;
		_affectScope = set.getEnum("affectScope", AffectScope.class);
		_affectObject = set.getEnum("affectObject", AffectObject.class);
	}
	
	/**
	 * Retrieves the {@code Skill} associated with this data.<br>
	 * This method fetches the skill from the internal {@code SkillHolder}.
	 * @return The {@code Skill} object.
	 */
	public Skill getSkill()
	{
		return _skill.getSkill();
	}
	
	/**
	 * Retrieves the initial delay for the skill.<br>
	 * This value determines how long to wait before the first activation.
	 * @return The {@code int} value of the initial delay.
	 */
	public int getInitialDelay()
	{
		return _initialDelay;
	}
	
	/**
	 * Retrieves the current delay value for this skill.<br>
	 * This value is used to determine the timing of the buffer effect.
	 * @return The current delay as an {@code int}.
	 */
	public int getDelay()
	{
		return _delay;
	}
	
	/**
	 * Retrieves the {@code AffectScope} for this skill data.<br>
	 * This defines the range or area of effect for the buffer.
	 * @return the {@code AffectScope} object.
	 */
	public AffectScope getAffectScope()
	{
		return _affectScope;
	}
	
	/**
	 * Retrieves the {@code AffectObject} associated with this skill data.<br>
	 * This object contains information about how the skill affects its target.
	 * @return The {@code AffectObject} instance.
	 */
	public AffectObject getAffectObject()
	{
		return _affectObject;
	}
}
