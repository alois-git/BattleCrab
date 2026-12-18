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
package ai.others;

import java.util.List;

import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.instance.Chest;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.targets.TargetType;

/**
 * This class provides the AI implementation for {@code Chest} objects.<br>
 * It handles the logic for how chests behave within the game world.
 * @author Fulminus, Mobius
 */
public class Chests extends Script
{
	// NPCs
	// @formatter:off
	private static final int[] TREASURE_CHESTS =
	{
		18265, 18266, 18267, 18268, 18269, 18270, 18271, 18272, 18273, 18274,
		18275, 18276, 18277, 18278, 18279, 18280, 18281, 18282, 18283, 18284,
		18285, 18286, 18287, 18288, 18289, 18290, 18291, 18292, 18293, 18294,
		18295, 18296, 18297, 18298, 21671, 21694, 21717, 21740, 21763, 21786,
		21801, 21802, 21803, 21804, 21805, 21806, 21807, 21808, 21809, 21810,
		21811, 21812, 21813, 21814, 21815, 21816, 21817, 21818, 21819, 21820,
		21821, 21822
	};
	// @formatter:on
	
	/**
	 * Initializes the {@code Chests} script.<br>
	 * Registers the treasure chest IDs for attack and skill visibility.
	 */
	private Chests()
	{
		addAttackId(TREASURE_CHESTS);
		addSkillSeeId(TREASURE_CHESTS);
		addSpellFinishedId(TREASURE_CHESTS);
	}
	
	/**
	 * Handles the logic when an NPC is targeted by a skill.<br>
	 * This method checks if the target is a {@code Chest}.<br>
	 * It triggers a treasure bomb if a box is forced open by an offensive skill.
	 * @param npc The NPC being targeted by the skill.
	 * @param caster The player who cast the skill.
	 * @param skill The skill that was used.
	 * @param targets A list of objects targeted by the skill.
	 * @param isSummon Indicates if the skill is a summon.
	 */
	@Override
	public void onSkillSee(Npc npc, Player caster, Skill skill, List<WorldObject> targets, boolean isSummon)
	{
		if (npc instanceof Chest)
		{
			// This behavior is only run when the target of skill is the passed npc (chest).
			// i.e. When the player is attempting to open the chest using a skill.
			boolean found = false;
			for (WorldObject target : targets)
			{
				if (target == npc)
				{
					found = true;
					break;
				}
			}
			
			if (!found)
			{
				return;
			}
			
			// Keys / unlock skills are handled by the OpenChest skill effect.
			if (skill.getTargetType() == TargetType.DOOR_TREASURE)
			{
				return;
			}
			
			// Only a box explodes when forced open by an offensive skill; a mimic retaliates as a normal monster.
			final Chest chest = ((Chest) npc);
			if (chest.isBox() && !chest.isInteracted())
			{
				chest.setInteracted();
				chest.treasureBomb();
			}
		}
	}
	
	/**
	 * Handles the logic when an entity attacks a chest.<br>
	 * This method checks if the {@code Npc} is a {@code Chest}.<br>
	 * It triggers a treasure bomb for boxes on their first interaction.
	 * @param npc The {@code Npc} being attacked.
	 * @param attacker The {@code Player} performing the attack.
	 * @param damage The amount of damage dealt to the target.
	 * @param isSummon Whether the attack was performed by a summoned entity.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		if (npc instanceof Chest)
		{
			// Only a box explodes on the first hit; a mimic retaliates as a normal monster.
			final Chest chest = ((Chest) npc);
			if (chest.isBox() && !chest.isInteracted())
			{
				chest.setInteracted();
				chest.treasureBomb();
			}
		}
	}
	
	/**
	 * Removes a treasure box without reward once it finishes casting its explosion, as retail does.
	 * @param npc The {@code Npc} that finished casting.
	 * @param player The {@code Player} that caused the cast, if any.
	 * @param skill The {@code Skill} that was cast.
	 */
	@Override
	public void onSpellFinished(Npc npc, Player player, Skill skill)
	{
		if ((npc instanceof Chest) && ((Chest) npc).isBox())
		{
			npc.deleteMe();
		}
	}
	
	/**
	 * This method serves as the entry point for the {@code Chests} class.<br>
	 * It initializes a new instance of the {@code Chests} object.
	 * @param args A list of command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new Chests();
	}
}
