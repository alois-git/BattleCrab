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
package handlers.chat.commands.admin;

import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.handler.IAdminCommandHandler;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;

/**
 * Handles administrative commands related to game points.<br>
 * This class allows administrators to manage and modify player currency or points via chat commands.
 * @author Mobius
 */
public class AdminGamePoints implements IAdminCommandHandler
{
	private static final String[] ADMIN_COMMANDS =
	{
		"admin_add_game_points",
		"admin_count_game_points",
		"admin_gamepoints",
		"admin_set_game_points",
		"admin_subtract_game_points"
	};
	
	/**
	 * Processes admin commands related to game points.<br>
	 * This method handles adding, setting, subtracting, and counting points.
	 * @param command The command string sent by the player.
	 * @param activeChar The {@code Player} who executed the command.
	 * @return Always returns {@code true}.
	 */
	@Override
	public boolean onCommand(String command, Player activeChar)
	{
		if (command.startsWith("admin_add_game_points"))
		{
			try
			{
				final String val = command.substring(22);
				if (!addGamePoints(activeChar, val))
				{
					activeChar.sendSysMessage("Usage: //add_game_points count");
				}
			}
			catch (StringIndexOutOfBoundsException e)
			{ // Case of missing parameter
				activeChar.sendSysMessage("Usage: //add_game_points count");
			}
		}
		else if (command.equals("admin_count_game_points"))
		{
			final WorldObject target = activeChar.getTarget();
			if ((target != null) && target.isPlayer())
			{
				final Player playerTarget = target.asPlayer();
				activeChar.sendMessage(playerTarget.getName() + " has a total of " + playerTarget.getGamePoints() + " game points.");
			}
			else
			{
				activeChar.sendSysMessage("You must select a player first.");
			}
		}
		else if (command.equals("admin_gamepoints"))
		{
			openGamePointsMenu(activeChar);
		}
		else if (command.startsWith("admin_set_game_points"))
		{
			try
			{
				final String val = command.substring(22);
				if (!setGamePoints(activeChar, val))
				{
					activeChar.sendSysMessage("Usage: //set_game_points count");
				}
			}
			catch (StringIndexOutOfBoundsException e)
			{
				// Case of missing parameter.
				activeChar.sendSysMessage("Usage: //set_game_points count");
			}
		}
		else if (command.startsWith("admin_subtract_game_points"))
		{
			try
			{
				final String val = command.substring(27);
				if (!subtractGamePoints(activeChar, val))
				{
					activeChar.sendSysMessage("Usage: //subtract_game_points count");
				}
			}
			catch (StringIndexOutOfBoundsException e)
			{
				// Case of missing parameter.
				activeChar.sendSysMessage("Usage: //subtract_game_points count");
			}
		}
		
		return true;
	}
	
	/**
	 * Opens the game points management menu for a specific player.<br>
	 * This method sends an {@code NpcHtmlMessage} to the target character.<br>
	 * The message loads the HTML file from the admin directory.
	 * @param activeChar The {@code Player} who will view the menu.
	 */
	private void openGamePointsMenu(Player activeChar)
	{
		final NpcHtmlMessage html = new NpcHtmlMessage();
		html.setFile(activeChar, "data/html/admin/game_points.htm");
		activeChar.sendPacket(html);
	}
	
	/**
	 * Adds game points to the target player.<br>
	 * Validates that the target is a {@code Player}.<br>
	 * Checks if the provided {@code value} is a positive number.
	 * @param admin The {@code Player} executing the command.
	 * @param value The amount of points to add as a {@code String}.
	 * @return {@code true} if the operation succeeded, otherwise {@code false}.
	 */
	private boolean addGamePoints(Player admin, String value)
	{
		final WorldObject target = admin.getTarget();
		Player player = null;
		if (target.isPlayer())
		{
			player = target.asPlayer();
		}
		else
		{
			admin.sendPacket(SystemMessageId.THAT_IS_THE_INCORRECT_TARGET);
			return false;
		}
		
		final Long points = Long.parseLong(value);
		if (points < 1)
		{
			admin.sendMessage("Invalid game point count.");
			return false;
		}
		
		final long currentPoints = player.getGamePoints();
		if (currentPoints < 1)
		{
			player.setGamePoints(points);
		}
		else
		{
			player.setGamePoints(currentPoints + points);
		}
		
		final String name = player.getName();
		admin.sendMessage("Added " + points + " game points to " + name + ".");
		admin.sendMessage(name + " has now a total of " + player.getGamePoints() + " game points.");
		return true;
	}
	
	/**
	 * Sets the game points for the target player.<br>
	 * This method updates the point total to the specified value.<br>
	 * It returns {@code false} if the target is not a {@code Player}.
	 * @param admin The {@code Player} who is executing the command.
	 * @param value The new game point amount as a {@code String}.
	 * @return {@code true} if the points were updated successfully, otherwise {@code false}.
	 */
	private boolean setGamePoints(Player admin, String value)
	{
		final WorldObject target = admin.getTarget();
		Player player = null;
		if (target.isPlayer())
		{
			player = target.asPlayer();
		}
		else
		{
			admin.sendPacket(SystemMessageId.THAT_IS_THE_INCORRECT_TARGET);
			return false;
		}
		
		final Long points = Long.parseLong(value);
		if (points < 0)
		{
			admin.sendMessage("Invalid game point count.");
			return false;
		}
		
		player.setGamePoints(points);
		admin.sendMessage(player.getName() + " has now a total of " + points + " game points.");
		return true;
	}
	
	/**
	 * Subtracts a specific amount of game points from the target player.<br>
	 * Validates that the target is a {@code Player}.<br>
	 * Ensures the point value is greater than {@code 0}.<br>
	 * Sets points to {@code 0} if the subtraction exceeds the current balance.
	 * @param admin The {@code Player} who is executing the command.
	 * @param value The amount of points to remove as a {@code String}.
	 * @return {@code true} if the operation succeeded, or {@code false} otherwise.
	 */
	private boolean subtractGamePoints(Player admin, String value)
	{
		final WorldObject target = admin.getTarget();
		Player player = null;
		if (target.isPlayer())
		{
			player = target.asPlayer();
		}
		else
		{
			admin.sendPacket(SystemMessageId.THAT_IS_THE_INCORRECT_TARGET);
			return false;
		}
		
		final Long points = Long.parseLong(value);
		if (points < 1)
		{
			admin.sendMessage("Invalid game point count.");
			return false;
		}
		
		final long currentPoints = player.getGamePoints();
		if (currentPoints <= points)
		{
			player.setGamePoints(0);
		}
		else
		{
			player.setGamePoints(currentPoints - points);
		}
		
		admin.sendMessage(player.getName() + " has now a total of " + player.getGamePoints() + " game points.");
		return true;
	}
	
	/**
	 * Retrieves the list of available admin game point commands.<br>
	 * This method returns all registered command strings for this handler.
	 * @return an array of {@code String} containing the command names.
	 */
	@Override
	public String[] getCommandList()
	{
		return ADMIN_COMMANDS;
	}
}
