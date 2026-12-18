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

import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.Summon;
import org.l2jmobius.gameserver.entity.actor.enums.creature.Race;
import org.l2jmobius.gameserver.entity.actor.holders.player.SummonRequestHolder;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the logic for the {@code CallParty} skill effect.<br>
 * It manages how players are summoned or interacted with during this specific action.
 * @author Adry_85, Mobius
 */
public class CallParty extends AbstractEffect
{
	/**
	 * Creates a new instance of the {@code CallParty} effect.<br>
	 * This constructor initializes the effect with specific conditions and stat sets.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public CallParty(StatSet params)
	{
	}
	
	/**
	 * Checks if the effect occurs immediately.<br>
	 * This method returns {@code true} for this specific effect.
	 * @return {@code true} if the effect is instant, otherwise {@code false}.
	 */
	@Override
	public boolean isInstant()
	{
		return true;
	}
	
	/**
	 * This method is triggered when the effect starts.<br>
	 * It teleports party members to the location of the {@code effector}.<br>
	 * The action only occurs if the {@code effector} is currently in a party.
	 * @param effector The creature who cast the skill.
	 * @param effected The creature who was hit by the skill.
	 * @param skill The skill that triggered this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (!effector.isInParty())
		{
			return;
		}
		
		for (Player partyMember : effector.getParty().getMembers())
		{
			if (SummonRequestHolder.checkSummonTargetStatus(partyMember, effector.asPlayer()) && (effector != partyMember))
			{
				// Siege weapons disappear when their summoner is summoned away.
				final Summon summon = partyMember.getSummon();
				if ((summon != null) && (summon.getTemplate().getRace() == Race.SIEGE_WEAPON))
				{
					summon.unSummon(partyMember);
				}
				
				partyMember.teleToLocation(effector.getLocation(), true);
			}
		}
	}
}
