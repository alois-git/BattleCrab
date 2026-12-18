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
package handlers.items;

import java.util.Set;

import org.l2jmobius.gameserver.config.RatesConfig;
import org.l2jmobius.gameserver.data.xml.PetData;
import org.l2jmobius.gameserver.data.xml.SkillData;
import org.l2jmobius.gameserver.entity.actor.Playable;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.instance.Pet;
import org.l2jmobius.gameserver.entity.item.enums.ItemProcessType;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.handler.IItemHandler;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.serverpackets.MagicSkillUse;
import org.l2jmobius.gameserver.network.serverpackets.SystemMessage;

/**
 * Handles the logic for items used to feed pets.<br>
 * This class processes pet food interactions and updates the associated {@code Pet} status.
 * @author Kerberos, Zoey76
 */
public class PetFood implements IItemHandler
{
	/**
	 * Handles the logic for using an item on a {@code Playable} entity.<br>
	 * This method checks if a pet can consume the specific item.<br>
	 * It then executes any skills associated with that item.
	 * @param playable The character or pet attempting to use the item.
	 * @param item The item instance being used.
	 * @param forceUse A flag indicating if the action should be forced.
	 * @return {@code true} if the item was successfully used, otherwise {@code false}.
	 */
	@Override
	public boolean onItemUse(Playable playable, Item item, boolean forceUse)
	{
		if (playable.isPet() && !playable.asPet().canEatFoodId(item.getId()))
		{
			playable.sendPacket(SystemMessageId.THIS_PET_CANNOT_USE_THIS_ITEM);
			return false;
		}
		
		final SkillHolder[] skills = item.getTemplate().getSkills();
		if (skills != null)
		{
			for (SkillHolder sk : skills)
			{
				useFood(playable, sk.getSkillId(), sk.getSkillLevel(), item);
			}
		}
		
		return true;
	}
	
	/**
	 * Processes the consumption of food by a pet or a mounted player.<br>
	 * Checks if the character is eligible to use the specific item.<br>
	 * Applies skill effects and handles item destruction if successful.
	 * @param activeChar The {@code Playable} entity attempting to use the food.
	 * @param skillId The unique identifier for the skill associated with the food.
	 * @param skillLevel The level of the skill to be applied.
	 * @param item The {@code Item} instance being consumed.
	 * @return {@code true} if the food was successfully used, otherwise {@code false}.
	 */
	private boolean useFood(Playable activeChar, int skillId, int skillLevel, Item item)
	{
		final Skill skill = SkillData.getInstance().getSkill(skillId, skillLevel);
		if (skill != null)
		{
			if (activeChar.isPet())
			{
				final Pet pet = activeChar.asPet();
				if (pet.destroyItem(ItemProcessType.NONE, item.getObjectId(), 1, null, false))
				{
					pet.broadcastSkillPacket(new MagicSkillUse(pet, pet, skillId, skillLevel, 0, 0), pet);
					pet.setCurrentFed(pet.getCurrentFed() + (skill.getFeed() * RatesConfig.PET_FOOD_RATE));
					pet.broadcastStatusUpdate();
					if (pet.isHungry())
					{
						pet.sendPacket(SystemMessageId.YOUR_PET_ATE_A_LITTLE_BUT_IS_STILL_HUNGRY);
					}
					
					return true;
				}
			}
			else if (activeChar.isPlayer())
			{
				final Player player = activeChar.asPlayer();
				if (player.isMounted())
				{
					final Set<Integer> foodIds = PetData.getInstance().getPetData(player.getMountNpcId()).getFood();
					if (foodIds.contains(item.getId()) && player.destroyItem(ItemProcessType.NONE, item.getObjectId(), 1, null, false))
					{
						player.broadcastSkillPacket(new MagicSkillUse(player, player, skillId, skillLevel, 0, 0), player);
						player.setCurrentFeed(player.getCurrentFeed() + skill.getFeed());
						return true;
					}
				}
				
				final SystemMessage sm = new SystemMessage(SystemMessageId.S1_CANNOT_BE_USED_DUE_TO_UNSUITABLE_TERMS);
				sm.addItemName(item);
				player.sendPacket(sm);
			}
		}
		
		return false;
	}
}
