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
package handlers.bypass.npc;

import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.instance.Merchant;
import org.l2jmobius.gameserver.handler.IBypassHandler;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;

/**
 * Handles the bypass action for purchasing shadow items from an NPC.<br>
 * This class processes the request when a player interacts with a specific merchant interface.
 */
public class BuyShadowItem implements IBypassHandler
{
	private static final String[] COMMANDS =
	{
		"BuyShadowItem"
	};
	
	/**
	 * Handles the command to display shadow item information.<br>
	 * This method checks if the target is a {@code Merchant}.<br>
	 * It sends an {@code NpcHtmlMessage} based on the player's level.
	 * @param command The name of the command being executed.
	 * @param player The {@code Player} who sent the command.
	 * @param target The {@code Creature} being interacted with.
	 * @return {@code true} if the command was processed successfully, otherwise {@code false}.
	 */
	@Override
	public boolean onCommand(String command, Player player, Creature target)
	{
		if (!(target instanceof Merchant))
		{
			return false;
		}
		
		final int objectId = target.asNpc().getObjectId();
		final NpcHtmlMessage html = new NpcHtmlMessage(objectId);
		if (player.getLevel() < 40)
		{
			html.setFile(player, "data/html/common/shadow_item-lowlevel.htm");
		}
		else if ((player.getLevel() >= 40) && (player.getLevel() < 46))
		{
			html.setFile(player, "data/html/common/shadow_item_d.htm");
		}
		else if ((player.getLevel() >= 46) && (player.getLevel() < 52))
		{
			html.setFile(player, "data/html/common/shadow_item_c.htm");
		}
		else if (player.getLevel() >= 52)
		{
			html.setFile(player, "data/html/common/shadow_item_b.htm");
		}
		
		html.replace("%objectId%", String.valueOf(objectId));
		player.sendPacket(html);
		
		return true;
	}
	
	/**
	 * Retrieves the list of valid commands for this handler.<br>
	 * This method returns the {@code COMMANDS} array.
	 * @return an array of {@code String} containing all supported commands.
	 */
	@Override
	public String[] getCommandList()
	{
		return COMMANDS;
	}
}
