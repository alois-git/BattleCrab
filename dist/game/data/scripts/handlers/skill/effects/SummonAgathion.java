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
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * Handles the logic for the {@code SummonAgathion} skill effect.<br>
 * This class manages the spawning and behavior of the Agathion entity.
 * @author Zoey76
 */
public class SummonAgathion extends AbstractEffect
{
	private final int _npcId;
	
	/**
	 * Creates a new instance of the {@code SummonAgathion} effect.<br>
	 * This constructor initializes the required conditions and stat sets.<br>
	 * It also extracts the {@code npcId} from the provided parameters.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public SummonAgathion(StatSet params)
	{
		if (params.isEmpty())
		{
			LOGGER.warning(getClass().getSimpleName() + ": must have parameters.");
		}
		
		_npcId = params.getInt("npcId", 0);
	}
	
	/**
	 * Checks if the effect happens immediately.<br>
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
	 * It checks if the {@code effected} creature is a {@code Player}.<br>
	 * If valid, it sets the Agathion ID for that player.<br>
	 * Finally, it broadcasts the updated information to other players.
	 * @param effector The creature that triggered the effect.
	 * @param effected The creature receiving the effect.
	 * @param skill The {@code Skill} used to trigger this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if ((effected == null) || !effected.isPlayer())
		{
			return;
		}
		
		final Player player = effected.asPlayer();
		player.setAgathionId(_npcId);
		player.broadcastUserInfo();
	}
}
