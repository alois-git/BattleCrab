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

import java.util.Collections;
import java.util.HashSet;
import java.util.Set;

import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.skill.AbnormalType;
import org.l2jmobius.gameserver.mechanics.skill.BuffInfo;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class implements the {@code Block Buff Slot} effect.<br>
 * It prevents the application of certain types of abnormal effects to a target.
 * @author Zoey76
 */
public class BlockAbnormalSlot extends AbstractEffect
{
	private final Set<AbnormalType> _blockAbnormalSlots;
	
	/**
	 * Creates a new {@code BlockAbnormalSlot} effect instance.<br>
	 * This constructor initializes the conditions and statistics for the effect.<br>
	 * It also parses specific abnormal slots from the {@code params} set.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public BlockAbnormalSlot(StatSet params)
	{
		final String blockBuffSlots = params.getString("slot", null);
		if ((blockBuffSlots != null) && !blockBuffSlots.isEmpty())
		{
			_blockAbnormalSlots = new HashSet<>();
			for (String slot : blockBuffSlots.split(";"))
			{
				_blockAbnormalSlots.add(AbnormalType.getAbnormalType(slot));
			}
		}
		else
		{
			_blockAbnormalSlots = Collections.<AbnormalType> emptySet();
		}
	}
	
	/**
	 * This method is called when the effect ends.<br>
	 * It removes the blocked abnormal types from the {@code effected} creature.
	 * @param effector The creature that cast the skill.
	 * @param effected The creature receiving the effect.
	 * @param skill The {@code Skill} used to apply the effect.
	 */
	@Override
	public void onExit(Creature effector, Creature effected, Skill skill)
	{
		// Keep the slots that another active effect still blocks.
		final Set<AbnormalType> slots = new HashSet<>(_blockAbnormalSlots);
		for (BuffInfo info : effected.getEffectList().getEffects())
		{
			if (info.getSkill() == skill)
			{
				continue;
			}
			
			for (AbstractEffect effect : info.getEffects())
			{
				if (effect instanceof BlockAbnormalSlot block)
				{
					slots.removeAll(block._blockAbnormalSlots);
				}
			}
		}
		
		effected.getEffectList().removeBlockedAbnormalTypes(slots);
	}
	
	/**
	 * This method is called when the effect starts.<br>
	 * It adds blocked abnormal types to the {@code effected} creature.
	 * @param effector The creature that cast the skill.
	 * @param effected The creature receiving the effect.
	 * @param skill The skill used to trigger this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void onStart(Creature effector, Creature effected, Skill skill, Item item)
	{
		effected.getEffectList().addBlockedAbnormalTypes(_blockAbnormalSlots);
	}
}
