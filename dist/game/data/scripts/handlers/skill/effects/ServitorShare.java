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

import java.util.HashMap;
import java.util.Map;

import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.Summon;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.effects.EffectFlag;
import org.l2jmobius.gameserver.mechanics.effects.EffectType;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.stats.Stat;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the {@code ServitorShare} skill effect.<br>
 * It manages how stats are shared between entities when this effect is active.
 * @author UnAfraid, Zoey76
 */
public class ServitorShare extends AbstractEffect
{
	private final Map<Stat, Double> _stats = new HashMap<>(9);
	
	/**
	 * Creates a new {@code ServitorShare} effect.<br>
	 * This constructor initializes the shared stats between entities.<br>
	 * It copies values from the provided {@code params} into an internal map.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public ServitorShare(StatSet params)
	{
		for (String key : params.getSet().keySet())
		{
			_stats.put(Stat.valueOfXml(key), params.getDouble(key, 1.));
		}
	}
	
	/**
	 * Retrieves the bitmask for this effect's flags.<br>
	 * This value identifies the specific behavior of the {@code ServitorShare} effect.
	 * @return The integer mask corresponding to {@code EffectFlag.SERVITOR_SHARE}.
	 */
	@Override
	public long getEffectFlags()
	{
		return EffectFlag.SERVITOR_SHARE.getMask();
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
	 * This method is called when the effect starts.<br>
	 * It assigns the shared stats to the {@code Player}.<br>
	 * If a {@code Summon} exists, it updates its info and starts regeneration.
	 * @param effector The creature that casts the skill.
	 * @param effected The creature that receives the effect.
	 * @param skill The skill being used.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void onStart(Creature effector, Creature effected, Skill skill, Item item)
	{
		super.onStart(effector, effected, skill, item);
		
		final Player player = effected.asPlayer();
		player.setServitorShare(_stats);
		
		final Summon summon = player.getSummon();
		if (summon != null)
		{
			summon.broadcastInfo();
			summon.getStatus().startHpMpRegeneration();
		}
	}
	
	/**
	 * This method is called when the effect expires.<br>
	 * It updates the stats of the affected creature and its servitors.<br>
	 * If the target is a summon, it recalculates its own stats.<br>
	 * If the target is a player, it also refreshes all their servitors.
	 * @param effector The {@code Creature} that cast the skill.
	 * @param effected The {@code Creature} receiving the effect.
	 * @param skill The {@code Skill} used to apply the effect.
	 */
	@Override
	public void onExit(Creature effector, Creature effected, Skill skill)
	{
		final Player player = effected.asPlayer();
		player.setServitorShare(null);
		
		final Summon summon = player.getSummon();
		if (summon != null)
		{
			final int maxHp = summon.getMaxHp();
			if (summon.getCurrentHp() > maxHp)
			{
				summon.setCurrentHp(maxHp);
			}
			
			final int maxMp = summon.getMaxMp();
			if (summon.getCurrentMp() > maxMp)
			{
				summon.setCurrentMp(maxMp);
			}
			
			summon.broadcastInfo();
		}
	}
}
