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

import org.l2jmobius.gameserver.data.xml.CubicData;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.holders.player.CubicList;
import org.l2jmobius.gameserver.entity.actor.instance.Cubic;
import org.l2jmobius.gameserver.entity.actor.templates.CubicTemplate;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * Handles the logic for the {@code SummonCubic} skill effect.<br>
 * This class manages the spawning and behavior of a {@code Cubic} entity.
 * @author Zoey76
 */
public class SummonCubic extends AbstractEffect
{
	private final int _cubicId;
	private final int _cubicLevel;
	private final int _cubicPower;
	private final int _cubicDuration;
	private final int _cubicDelay;
	private final int _cubicMaxCount;
	private final int _cubicSkillChance;
	
	/**
	 * Creates a new {@code SummonCubic} effect.<br>
	 * This constructor initializes the cubic properties from the provided parameters.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public SummonCubic(StatSet params)
	{
		_cubicId = params.getInt("cubicId", -1);
		_cubicLevel = params.getInt("cubicLvl", params.getInt("cubicSkillLevel", 0));
		_cubicPower = params.getInt("cubicPower", 0);
		_cubicDuration = params.getInt("cubicDuration", 0);
		_cubicDelay = params.getInt("cubicDelay", 0);
		_cubicMaxCount = params.getInt("cubicMaxCount", -1);
		_cubicSkillChance = params.getInt("cubicSkillChance", 0);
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
	 * Handles the logic when a cubic is summoned.<br>
	 * This method validates the target and summons the correct {@code Cubic} based on the skill level.<br>
	 * It ensures the player does not exceed their maximum cubic count.
	 * @param effector The creature that triggered the effect.
	 * @param effected The creature receiving the effect.
	 * @param skill The skill being used to trigger this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if ((effected == null) || !effected.isPlayer() || effected.isAlikeDead())
		{
			return;
		}
		
		if (_cubicId < 0)
		{
			LOGGER.warning(getClass().getSimpleName() + ": Invalid cubic id: " + _cubicId + " skillId: " + skill.getId());
			return;
		}
		
		final Player player = effected.asPlayer();
		if (player.getObserverMode().isActive() || player.isMounted())
		{
			return;
		}
		
		int cubicTemplateLevel = _cubicLevel > 0 ? _cubicLevel : skill.getLevel();
		if ((_cubicLevel <= 0) && (cubicTemplateLevel > 100))
		{
			cubicTemplateLevel = ((skill.getLevel() - 100) / 7) + 8;
		}
		
		final CubicTemplate template = CubicData.getInstance().getCubicTemplate(_cubicId, cubicTemplateLevel);
		if (template == null)
		{
			LOGGER.warning(getClass().getSimpleName() + ": Missing cubic template. cubicId: " + _cubicId + " level: " + cubicTemplateLevel + " skillId: " + skill.getId());
			return;
		}
		
		final CubicList cubicList = player.getCubicList();
		final Cubic cubic = cubicList.getById(_cubicId);
		if (cubic != null)
		{
			cubicList.remove(_cubicId);
		}
		else
		{
			final int allowedCubicCount = Math.max(1, player.getStat().getMaxCubicCount());
			while (cubicList.size() >= allowedCubicCount)
			{
				if (cubicList.removeFirst() == null)
				{
					break;
				}
			}
		}
		
		cubicList.add(_cubicId, template.getLevel(), _cubicPower, _cubicDelay, _cubicSkillChance, _cubicMaxCount, _cubicDuration, effected != effector);
		player.broadcastUserInfo();
	}
}
