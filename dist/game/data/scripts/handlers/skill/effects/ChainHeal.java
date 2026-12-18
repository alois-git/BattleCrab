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
import java.util.List;

import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Playable;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.entity.zone.ZoneId;
import org.l2jmobius.gameserver.geoengine.GeoEngine;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.effects.EffectType;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.serverpackets.SystemMessage;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the logic for a chained healing effect.<br>
 * It gathers the friendly targets around the effected creature, orders them by health ratio<br>
 * and restores a percentage of each one's maximum health that decreases along the chain.
 * @author Altur
 */
public class ChainHeal extends AbstractEffect
{
	private final int _count;
	private final int _power;
	private final int _step;
	private final int _floor;
	
	/**
	 * Creates a new {@code ChainHeal} effect.<br>
	 * This constructor initializes the effect with specific conditions and stat sets.<br>
	 * It also extracts the chain length, power, step and floor values from the {@code params} set.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public ChainHeal(StatSet params)
	{
		_count = params.getInt("count", 0);
		_power = params.getInt("power", 0);
		_step = params.getInt("step", 0);
		_floor = params.getInt("floor", 0);
	}
	
	@Override
	public EffectType getEffectType()
	{
		return EffectType.HEAL;
	}
	
	@Override
	public boolean isInstant()
	{
		return true;
	}
	
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if ((effected == null) || effected.isDead() || effected.isDoor())
		{
			return;
		}
		
		final Player player = effector.asPlayer();
		final List<Creature> targets = new ArrayList<>();
		targets.add(effected);
		if ((player == null) || !player.isInOlympiadMode())
		{
			World.forEachVisibleObjectInRange(effected, Playable.class, skill.getAffectRange(), nearby ->
			{
				if ((nearby == effected) || !canHeal(player, nearby))
				{
					return;
				}
				
				targets.add(nearby);
			});
		}
		
		targets.sort((first, second) -> Double.compare(first.getCurrentHp() / first.getMaxHp(), second.getCurrentHp() / second.getMaxHp()));
		
		for (int i = Math.min(_count, targets.size()) - 1; i >= 0; i--)
		{
			final int percent = Math.max(_power - (_step * i), _floor);
			if (percent <= 0)
			{
				continue;
			}
			
			final Creature target = targets.get(i);
			final double currentHp = target.getCurrentHp();
			double amount = (target.getMaxHp() * percent) / 100.0;
			
			// Prevents overheal and negative amount
			amount = Math.max(Math.min(amount, target.getMaxRecoverableHp() - currentHp), 0);
			if (amount != 0)
			{
				target.setCurrentHp(amount + currentHp);
			}
			
			SystemMessage sm;
			if (effector.getObjectId() != target.getObjectId())
			{
				sm = new SystemMessage(SystemMessageId.S2_HP_HAS_BEEN_RESTORED_BY_S1);
				sm.addString(effector.getName());
			}
			else
			{
				sm = new SystemMessage(SystemMessageId.S1_HP_HAS_BEEN_RESTORED);
			}
			
			sm.addInt((int) amount);
			target.sendPacket(sm);
		}
	}
	
	/**
	 * Validates if a {@code Playable} may receive a link of the chain.<br>
	 * This method mirrors the friendly area checks of visibility, life status and social relationships.
	 * @param player The {@code Player} casting the skill, or {@code null} when the caster is not player backed.
	 * @param target The {@code Playable} being checked as a potential link.
	 * @return {@code true} if the target may be healed, {@code false} otherwise.
	 */
	private boolean canHeal(Player player, Playable target)
	{
		if (target.isAlikeDead())
		{
			return false;
		}
		
		if ((player != null) && !GeoEngine.getInstance().canSeeTarget(player, target))
		{
			return false;
		}
		
		final Player targetPlayer = target.asPlayer();
		if ((player == null) || (targetPlayer == null) || (player == targetPlayer))
		{
			return true;
		}
		
		if (targetPlayer.getObserverMode().isActive() || targetPlayer.isInOlympiadMode())
		{
			return false;
		}
		
		if (player.isInDuelWith(target))
		{
			return false;
		}
		
		if (player.isAtWarWith(target))
		{
			return false;
		}
		
		if (player.isInPartyWith(target))
		{
			return true;
		}
		
		if (target.isInsideZone(ZoneId.PVP))
		{
			return false;
		}
		
		if (player.isInClanWith(target) || player.isInAllyWith(target) || player.isInCommandChannelWith(target))
		{
			return true;
		}
		
		return (targetPlayer.getPvpFlag() == 0) && (targetPlayer.getKarma() <= 0);
	}
}
