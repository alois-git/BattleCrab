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

import org.l2jmobius.gameserver.data.xml.MapRegionData;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.enums.player.TeleportWhereType;
import org.l2jmobius.gameserver.entity.actor.instance.Guard;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.entity.spawns.Spawn;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.effects.EffectType;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class handles the logic for the {@code Escape} skill effect.<br>
 * It defines how a creature reacts when triggered by this specific mechanic.
 * @author Adry_85
 */
public class Escape extends AbstractEffect
{
	private final TeleportWhereType _escapeType;
	
	/**
	 * Creates a new {@code Escape} effect.<br>
	 * This constructor initializes the effect with specific conditions and statistics.<br>
	 * It also retrieves the teleport type from the parameters.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public Escape(StatSet params)
	{
		_escapeType = params.getEnum("escapeType", TeleportWhereType.class, null);
	}
	
	/**
	 * Retrieves the type of effect associated with this instance.<br>
	 * This method returns a constant value from {@code EffectType}.
	 * @return the {@code EffectType} for this escape effect.
	 */
	@Override
	public EffectType getEffectType()
	{
		return EffectType.TELEPORT;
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
	 * This method is called when the effect begins.<br>
	 * It handles the teleportation logic for the {@code effected} creature.<br>
	 * If the target is a {@code Guard}, it returns to its spawn point.<br>
	 * Otherwise, it teleports based on the defined {@code _escapeType}.
	 * @param effector The creature that triggered the effect.
	 * @param effected The creature receiving the effect.
	 * @param skill The skill used to trigger this effect.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		if (_escapeType == null)
		{
			return;
		}
		
		if (effected instanceof Guard)
		{
			final Spawn spawn = effected.asNpc().getSpawn();
			effected.teleToLocation(spawn);
			effected.setHeading(spawn.getHeading());
		}
		else
		{
			effected.teleToLocation(MapRegionData.getInstance().getTeleToLocation(effected, _escapeType), true);
			effected.asPlayer().setIn7sDungeon(false);
			effected.setInstanceById(0);
		}
	}
}
