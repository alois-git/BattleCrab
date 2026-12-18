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

import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.effects.EffectFlag;
import org.l2jmobius.gameserver.mechanics.effects.EffectType;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the {@code Stun} status effect.<br>
 * It prevents a {@code Creature} from performing actions for a specific duration.
 * @author mkizub
 */
public class Stun extends AbstractEffect
{
	/**
	 * Creates a new {@code Stun} effect.<br>
	 * This constructor initializes the stun with specific conditions and statistics.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public Stun(StatSet params)
	{
	}
	
	/**
	 * Retrieves the bitmask for this effect's flags.<br>
	 * This method returns the value associated with {@code EffectFlag.STUNNED}.
	 * @return The integer mask representing the stun status.
	 */
	@Override
	public long getEffectFlags()
	{
		return EffectFlag.STUNNED.getMask();
	}
	
	/**
	 * Retrieves the type of effect associated with this instance.<br>
	 * This method returns a constant value from {@code EffectType}.
	 * @return The {@code EffectType} for this stun effect.
	 */
	@Override
	public EffectType getEffectType()
	{
		return EffectType.STUN;
	}
	
	/**
	 * Handles the logic when a stun effect ends.<br>
	 * This method removes the stun status from the target.<br>
	 * It also manages how summons behave after being unstunned.
	 * @param effector The creature that caused the effect.
	 * @param effected The creature receiving the effect.
	 * @param skill The skill used to apply the effect.
	 */
	@Override
	public void onExit(Creature effector, Creature effected, Skill skill)
	{
		if ((effected == null) || effected.isRaid())
		{
			return;
		}
		
		effected.stopStunning(false);
		if (effected.isSummon())
		{
			final Player asPlayer = effected.asPlayer();
			if ((effector != null) && !effector.isDead())
			{
				if (effector.isPlayable() && (asPlayer.getPvpFlag() == 0))
				{
					effected.getAI().setIntentionMoveTo(asPlayer);
				}
				else
				{
					effected.asSummon().doAttack(effector);
				}
			}
			else
			{
				effected.getAI().setIntentionMoveTo(asPlayer);
			}
		}
	}
	
	/**
	 * Checks if the effect can be applied to the target.<br>
	 * Raid bosses are immune, checked here so that the effect flag is not applied to them either.
	 * @param effector The {@code Creature} casting the skill.
	 * @param effected The {@code Creature} receiving the effect.
	 * @param skill The {@code Skill} being used.
	 * @return {@code true} if the effect can start, otherwise {@code false}.
	 */
	@Override
	public boolean canStart(Creature effector, Creature effected, Skill skill)
	{
		return (effected != null) && !effected.isRaid();
	}
	
	/**
	 * This method is called when the effect begins.<br>
	 * If valid, it triggers the stun state on the target.
	 * @param effector The creature that caused the effect.
	 * @param effected The creature receiving the effect.
	 * @param skill The skill used to apply this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void onStart(Creature effector, Creature effected, Skill skill, Item item)
	{
		effected.startStunning();
	}
}
