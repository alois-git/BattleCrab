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

import java.util.logging.Level;

import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.groups.Party;
import org.l2jmobius.gameserver.handler.IBypassHandler;
import org.l2jmobius.gameserver.managers.DimensionalRiftManager;

/**
 * Handles the bypass logic for {@code DimensionalRift} NPCs.<br>
 * This class manages interactions related to rift mechanics within the game world.
 */
public class Rift implements IBypassHandler
{
	private static final String[] COMMANDS =
	{
		"enterrift",
		"changeriftroom",
		"exitrift"
	};
	
	/**
	 * Processes bypass commands for the Dimensional Rift.<br>
	 * This method checks if the {@code target} is an NPC before executing logic.<br>
	 * It handles entering, changing rooms, and exiting the rift.
	 * @param command The command string sent by the player.
	 * @param player The {@code Player} instance who sent the command.
	 * @param target The {@code Creature} being interacted with.
	 * @return {@code true} if the command was successfully processed, otherwise {@code false}.
	 */
	@Override
	public boolean onCommand(String command, Player player, Creature target)
	{
		if (!target.isNpc())
		{
			return false;
		}
		
		final String lowerCommand = command.toLowerCase();
		if (lowerCommand.startsWith(COMMANDS[0])) // EnterRift
		{
			try
			{
				final Byte b1 = Byte.parseByte(command.substring(10)); // Selected Area: Recruit, Soldier etc
				DimensionalRiftManager.getInstance().start(player, b1, target.asNpc());
				return true;
			}
			catch (Exception e)
			{
				LOGGER.log(Level.WARNING, "Exception in " + getClass().getSimpleName(), e);
			}
		}
		else
		{
			final Party party = player.getParty();
			final boolean inRift = player.isInParty() && party.isInDimensionalRift();
			if (lowerCommand.startsWith(COMMANDS[1])) // ChangeRiftRoom
			{
				if (inRift)
				{
					party.getDimensionalRift().manualTeleport(player, target.asNpc());
				}
				else
				{
					DimensionalRiftManager.getInstance().handleCheat(player, target.asNpc());
				}
				
				return true;
			}
			else if (lowerCommand.startsWith(COMMANDS[2])) // ExitRift
			{
				if (inRift)
				{
					party.getDimensionalRift().manualExitRift(player, target.asNpc());
				}
				else
				{
					DimensionalRiftManager.getInstance().handleCheat(player, target.asNpc());
				}
			}
			
			return true;
		}
		
		return false;
	}
	
	/**
	 * Retrieves the list of valid commands for this handler.<br>
	 * These commands are used to interact with the {@code Rift}.
	 * @return an array of {@code String} containing all available commands.
	 */
	@Override
	public String[] getCommandList()
	{
		return COMMANDS;
	}
}
