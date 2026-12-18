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

import java.util.ArrayList;
import java.util.Collections;
import java.util.EnumMap;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;

import org.l2jmobius.commons.threads.ThreadPool;
import org.l2jmobius.commons.util.Rnd;
import org.l2jmobius.gameserver.config.custom.CancelReturnConfig;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.holders.creature.EffectList;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.effects.EffectType;
import org.l2jmobius.gameserver.mechanics.skill.AbnormalType;
import org.l2jmobius.gameserver.mechanics.skill.BuffInfo;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class implements an effect that dispels buffs based on a specific slot probability.<br>
 * It determines whether to remove an effect from a creature by checking a random chance against the defined probability.
 * @author Adry_85, Zoey76, Naker
 */
public class DispelBySlotProbability extends AbstractEffect
{
	private final String _dispel;
	private final Map<AbnormalType, Short> _dispelAbnormals;
	private final int _rate;
	
	/**
	 * Creates a new {@code DispelBySlotProbability} effect instance.<br>
	 * This constructor initializes the dispel logic using provided conditions and parameters.<br>
	 * It parses the dispel types and success rate from the {@code params} set.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public DispelBySlotProbability(StatSet params)
	{
		_dispel = params.getString("dispel", null);
		_rate = params.getInt("rate", 0);
		
		if ((_dispel != null) && !_dispel.isEmpty())
		{
			_dispelAbnormals = new EnumMap<>(AbnormalType.class);
			
			for (String ngtStack : _dispel.split(";"))
			{
				final String[] ngt = ngtStack.split(",");
				_dispelAbnormals.put(AbnormalType.getAbnormalType(ngt[0]), Short.MAX_VALUE);
			}
		}
		else
		{
			_dispelAbnormals = Collections.<AbnormalType, Short> emptyMap();
		}
	}
	
	/**
	 * Retrieves the type of effect associated with this instance.<br>
	 * This method returns a constant value from the {@code EffectType} enum.
	 * @return The {@code EffectType} for this effect.
	 */
	@Override
	public EffectType getEffectType()
	{
		return EffectType.DISPEL;
	}
	
	/**
	 * Checks if the effect is triggered instantly.<br>
	 * This method always returns {@code true}.
	 * @return {@code true} if the effect is instant.
	 */
	@Override
	public boolean isInstant()
	{
		return true;
	}
	
	/**
	 * Handles the logic when this effect is first applied.<br>
	 * It attempts to remove specific abnormal effects from the target based on a probability rate.<br>
	 * If an effect is removed, it may be reapplied after a delay depending on the configuration.
	 * @param effector The creature that triggered the effect.
	 * @param effected The creature receiving the effect.
	 * @param skill The skill used to trigger this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (_dispelAbnormals.isEmpty() || (effected == null) || effected.isRaid())
		{
			return;
		}
		
		if (!CancelReturnConfig.CANCEL_RETURN_ON)
		{
			normalCancel(effected);
			return;
		}
		
		if ((effector.isPlayer() && !CancelReturnConfig.CANCEL_RETURN_PLAYER) || ((effector.isMonster() || effector.isRaid()) && !CancelReturnConfig.CANCEL_RETURN_MOB))
		{
			normalCancel(effected);
			return;
		}
		
		if (!CancelReturnConfig.CANCEL_RETURN_PLAYER_OLYS && effected.isPlayer() && effected.asPlayer().isInOlympiadMode())
		{
			normalCancel(effected);
			return;
		}
		
		final EffectList effectList = effected.getEffectList();
		final List<BuffInfo> canceled = new ArrayList<>();
		for (Entry<AbnormalType, Short> entry : _dispelAbnormals.entrySet())
		{
			if (Rnd.get(100) < _rate)
			{
				final BuffInfo toDispel = effectList.getFirstBuffInfoByAbnormalType(entry.getKey());
				if ((toDispel != null) && ((entry.getValue() < 0) || (entry.getValue() >= toDispel.getSkill().getAbnormalLevel())))
				{
					canceled.add(toDispel);
					effectList.stopEffects(entry.getKey());
				}
			}
		}
		
		if (canceled.isEmpty())
		{
			return;
		}
		
		ThreadPool.schedule(() ->
		{
			if (!effected.isPlayer() || effected.isDead() || !effected.asPlayer().isOnline())
			{
				return;
			}
			
			for (BuffInfo oldInfo : canceled)
			{
				final Skill sk = oldInfo.getSkill();
				final int timeLeft = oldInfo.getTime();
				
				if ((sk == null) || (timeLeft <= 0))
				{
					continue;
				}
				
				if (effected.getEffectList().getBuffInfoBySkillId(sk.getId()) != null)
				{
					continue;
				}
				
				sk.applyEffects(effected, effected);
				
				final BuffInfo newInfo = effected.getEffectList().getBuffInfoBySkillId(sk.getId());
				if (newInfo != null)
				{
					newInfo.setAbnormalTime(timeLeft);
				}
			}
			
		}, CancelReturnConfig.TIME_TO_RETURN);
	}
	
	/**
	 * Cancels specific effects on a target creature.<br>
	 * It checks if the effect is replaceable and matches the required abnormal type.<br>
	 * The cancellation happens based on a random chance.
	 * @param effected The {@code Creature} that will have its effects removed.
	 */
	private void normalCancel(Creature effected)
	{
		final EffectList effectList = effected.getEffectList();
		for (Entry<AbnormalType, Short> entry : _dispelAbnormals.entrySet())
		{
			if (Rnd.get(100) < _rate)
			{
				final BuffInfo toDispel = effectList.getFirstBuffInfoByAbnormalType(entry.getKey());
				if (toDispel != null)
				{
					effectList.stopEffects(entry.getKey());
				}
			}
		}
	}
}
