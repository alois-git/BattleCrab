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
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;

import org.l2jmobius.commons.util.Rnd;
import org.l2jmobius.gameserver.config.RatesConfig;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.item.enums.ItemProcessType;
import org.l2jmobius.gameserver.entity.item.holders.ExtractableProductItem;
import org.l2jmobius.gameserver.entity.item.holders.RestorationItemHolder;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.effects.AbstractEffect;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.serverpackets.InventoryUpdate;
import org.l2jmobius.gameserver.network.serverpackets.SystemMessage;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * Implements the restoration random effect for item skills.<br>
 * This effect allows items to be extracted upon usage and can be applied to targets.<br>
 * It handles the logic for generating new items from existing ones.
 * @author Zoey76, Mobius
 */
public class RestorationRandom extends AbstractEffect
{
	private final List<ExtractableProductItem> _products = new ArrayList<>();
	
	/**
	 * Creates a new {@code RestorationRandom} effect.<br>
	 * This constructor initializes the effect with specific conditions and stat sets.<br>
	 * It also parses the item groups from the {@code params} set to determine possible extraction results.
	 * @param params The {@code StatSet} containing the configuration values for this effect.
	 */
	public RestorationRandom(StatSet params)
	{
		for (StatSet group : params.getList("items", StatSet.class))
		{
			final List<RestorationItemHolder> items = new ArrayList<>();
			for (StatSet item : group.getList(".", StatSet.class))
			{
				items.add(new RestorationItemHolder(item.getInt(".id"), item.getInt(".count"), item.getInt(".minEnchant", 0), item.getInt(".maxEnchant", 0)));
			}
			
			_products.add(new ExtractableProductItem(items, group.getFloat(".chance")));
		}
	}
	
	/**
	 * Checks if the effect is triggered immediately.<br>
	 * This method always returns {@code true}.
	 * @return {@code true} if the effect is instant.
	 */
	@Override
	public boolean isInstant()
	{
		return true;
	}
	
	/**
	 * Handles the logic for extracting items when a restoration skill starts.<br>
	 * It calculates which items to create based on random chances.<br>
	 * If successful, it adds the new items to the player's inventory.
	 * @param effector The creature that performed the action.
	 * @param effected The creature who received the effect.
	 * @param skill The skill being executed.
	 * @param item The {@code Item} used in the action, if any.
	 */
	@Override
	public void instant(Creature effector, Creature effected, Skill skill, Item item)
	{
		final double rndNum = 100 * Rnd.nextDouble();
		double chance = 0;
		double chanceFrom = 0;
		final List<RestorationItemHolder> creationList = new ArrayList<>();
		
		// Explanation for future changes:
		// You get one chance for the current skill, then you may land in one of the areas like a roulette.
		// Example: for an item like Id1,A1,30;Id2,A2,50;Id3,A3,20;
		// #---#-----#--#
		// If your chance equals 45%, you fall into the second zone of 30-80.
		// Meaning you get the second production list.
		// Calculate extraction
		for (ExtractableProductItem expi : _products)
		{
			chance = expi.getChance();
			if ((rndNum >= chanceFrom) && (rndNum <= (chance + chanceFrom)))
			{
				creationList.addAll(expi.getItems());
				break;
			}
			
			chanceFrom += chance;
		}
		
		final Player player = effected.asPlayer();
		if (creationList.isEmpty())
		{
			player.sendPacket(SystemMessageId.THERE_WAS_NOTHING_FOUND_INSIDE_OF_THAT);
			return;
		}
		
		final Map<Item, Integer> extractedItems = new HashMap<>();
		for (RestorationItemHolder createdItem : creationList)
		{
			if ((createdItem.getId() <= 0) || (createdItem.getCount() <= 0))
			{
				continue;
			}
			
			final int itemCount = (int) (createdItem.getCount() * RatesConfig.RATE_EXTRACTABLE);
			final Item newItem = player.addItem(ItemProcessType.REWARD, createdItem.getId(), itemCount, effector, false);
			
			if (createdItem.getMaxEnchant() > 0)
			{
				newItem.setEnchantLevel(Rnd.get(createdItem.getMinEnchant(), createdItem.getMaxEnchant()));
			}
			
			if (extractedItems.containsKey(newItem))
			{
				extractedItems.put(newItem, extractedItems.get(newItem) + itemCount);
			}
			else
			{
				extractedItems.put(newItem, itemCount);
			}
		}
		
		if (!extractedItems.isEmpty())
		{
			final InventoryUpdate playerIU = new InventoryUpdate();
			for (Entry<Item, Integer> entry : extractedItems.entrySet())
			{
				final Item key = entry.getKey();
				if (key.getTemplate().isStackable())
				{
					playerIU.addModifiedItem(key);
				}
				else
				{
					for (Item itemInstance : player.getInventory().getAllItemsByItemId(key.getId()))
					{
						playerIU.addModifiedItem(itemInstance);
					}
				}
				
				sendMessage(player, key, entry.getValue().intValue());
			}
			
			player.sendInventoryUpdate(playerIU);
		}
	}
	
	/**
	 * Sends a notification message to the player.<br>
	 * The message content depends on the item count and enchantment status.
	 * @param player The {@code Player} who will receive the message.
	 * @param item The {@code Item} that was picked up or used.
	 * @param count The number of items received.
	 */
	private void sendMessage(Player player, Item item, int count)
	{
		final SystemMessage sm;
		if (count > 1)
		{
			sm = new SystemMessage(SystemMessageId.YOU_HAVE_OBTAINED_S2_S1);
			sm.addItemName(item);
			sm.addInt(count);
		}
		else if (item.isEnchanted())
		{
			sm = new SystemMessage(SystemMessageId.YOU_HAVE_OBTAINED_A_S1_S2);
			sm.addInt(item.getEnchantLevel());
			sm.addItemName(item);
		}
		else
		{
			sm = new SystemMessage(SystemMessageId.YOU_HAVE_OBTAINED_S1);
			sm.addItemName(item);
		}
		
		player.sendPacket(sm);
	}
}
