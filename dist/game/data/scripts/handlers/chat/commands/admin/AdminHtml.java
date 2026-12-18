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
package handlers.chat.commands.admin;

import java.io.File;
import java.util.StringTokenizer;

import org.l2jmobius.gameserver.cache.HtmCache;
import org.l2jmobius.gameserver.config.ServerConfig;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.handler.IAdminCommandHandler;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;

/**
 * Handles the execution of admin commands that display HTML content to players.<br>
 * It processes requests to send {@code NpcHtmlMessage} packets based on specific command inputs.
 * @author NosBit
 */
public class AdminHtml implements IAdminCommandHandler
{
	private static final String[] ADMIN_COMMANDS =
	{
		"admin_html",
		"admin_loadhtml"
	};
	
	/**
	 * Processes administrative commands for displaying HTML content.<br>
	 * It checks the {@code command} string and executes the corresponding action.
	 * @param command The full command string entered by the player.
	 * @param activeChar The {@code Player} who executed the command.
	 * @return {@code true} if the command was processed successfully, otherwise {@code false}.
	 */
	@Override
	public boolean onCommand(String command, Player activeChar)
	{
		final StringTokenizer st = new StringTokenizer(command, " ");
		final String actualCommand = st.nextToken();
		switch (actualCommand.toLowerCase())
		{
			case "admin_html":
			{
				if (!st.hasMoreTokens())
				{
					activeChar.sendSysMessage("Usage: //html path");
					return false;
				}
				
				final String path = st.nextToken();
				showAdminHtml(activeChar, path);
				break;
			}
			case "admin_loadhtml":
			{
				if (!st.hasMoreTokens())
				{
					activeChar.sendSysMessage("Usage: //loadhtml path");
					return false;
				}
				
				final String path = st.nextToken();
				showHtml(activeChar, path, true);
				break;
			}
		}
		
		return true;
	}
	
	/**
	 * Displays an HTML page to a specific player.<br>
	 * This method loads the file from the admin directory.
	 * @param activeChar The {@code Player} who will view the content.
	 * @param path The relative file path of the HTML to display.
	 */
	public static void showAdminHtml(Player activeChar, String path)
	{
		showHtml(activeChar, "data/html/admin/" + path, false);
	}
	
	/**
	 * Displays an HTML message to a specific player.<br>
	 * This method handles both cached and fresh file loads.
	 * @param activeChar The {@code Player} who will receive the message.
	 * @param path The file path of the HTML content to display.
	 * @param reload If {@code true}, the system loads the file from disk instead of using the cache.
	 */
	private static void showHtml(Player activeChar, String path, boolean reload)
	{
		String content = null;
		if (!reload)
		{
			content = HtmCache.getInstance().getHtm(activeChar, path);
		}
		else
		{
			final File file = new File(ServerConfig.DATAPACK_ROOT, path);
			content = HtmCache.getInstance().loadFile(file);
		}
		
		final NpcHtmlMessage html = new NpcHtmlMessage();
		if (content != null)
		{
			html.setHtml(content);
		}
		else
		{
			html.setHtml("<html><body>My text is missing:<br>" + path + "</body></html>");
		}
		
		activeChar.sendPacket(html);
	}
	
	/**
	 * Returns the list of available admin commands.<br>
	 * This method provides the strings used to identify valid commands for this handler.
	 * @return an array of {@code String} containing all supported command names.
	 */
	@Override
	public String[] getCommandList()
	{
		return ADMIN_COMMANDS;
	}
}
