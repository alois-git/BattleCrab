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
package handlers.chat.channels;

import org.l2jmobius.gameserver.config.GeneralConfig;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.handler.IChatHandler;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.network.serverpackets.CreatureSay;

/**
 * Handles chat messages specifically for the battlefield channel.<br>
 * It manages how players communicate within this specific game area.
 * @author Gigiikun
 */
public class ChatBattlefield implements IChatHandler
{
	private static final ChatType[] CHAT_TYPES =
	{
		ChatType.BATTLEFIELD,
	};
	
	/**
	 * Handles chat messages sent on the battlefield channel.<br>
	 * It checks if the {@code activeChar} is allowed to speak.<br>
	 * Messages are only sent to players on the same siege side.
	 * @param type The {@code ChatType} of the message.
	 * @param activeChar The {@code Player} who is sending the message.
	 * @param target The name of the target recipient, if any.
	 * @param text The content of the chat message.
	 */
	@Override
	public void onChat(ChatType type, Player activeChar, String target, String text)
	{
		final int siegeSide = activeChar.getSiegeSide();
		if (siegeSide > 0)
		{
			if (activeChar.isChatBanned() && GeneralConfig.BAN_CHAT_CHANNELS.contains(type))
			{
				activeChar.sendPacket(SystemMessageId.CHATTING_IS_CURRENTLY_PROHIBITED_IF_YOU_TRY_TO_CHAT_BEFORE_THE_PROHIBITION_IS_REMOVED_THE_PROHIBITION_TIME_WILL_BECOME_EVEN_LONGER);
				return;
			}
			
			final CreatureSay cs = new CreatureSay(activeChar, type, activeChar.getName(), text);
			for (Player player : World.getPlayers())
			{
				if (player.getSiegeSide() == siegeSide)
				{
					player.sendPacket(cs);
				}
			}
		}
	}
	
	/**
	 * Retrieves the list of supported chat types for this handler.<br>
	 * This method returns an array of {@code ChatType}.
	 * @return An array containing all valid {@code ChatType} values.
	 */
	@Override
	public ChatType[] getChatTypeList()
	{
		return CHAT_TYPES;
	}
}
