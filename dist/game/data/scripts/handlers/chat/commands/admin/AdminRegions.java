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

import java.awt.Color;

import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.WorldRegion;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.handler.IAdminCommandHandler;
import org.l2jmobius.gameserver.network.serverpackets.ExServerPrimitive;

/**
 * This class handles administrative commands related to {@code WorldRegion} management.<br>
 * It allows administrators to modify region properties and visibility within the game world.
 * @author Mobius
 */
public class AdminRegions implements IAdminCommandHandler
{
	private static final String[] ADMIN_COMMANDS =
	{
		"admin_region",
		"admin_regions",
		"admin_show_region",
		"admin_show_regions",
		"admin_showregion",
		"admin_showregions",
		"admin_region_clear",
		"admin_regions_clear",
		"admin_regionclear",
		"admin_regionsclear"
	};
	
	/**
	 * Handles the execution of admin region commands.<br>
	 * This method visualizes world regions for the player.<br>
	 * It can also clear existing debug visuals.
	 * @param command The command string sent by the player.
	 * @param activeChar The {@code Player} who executed the command.
	 * @return Always returns {@code true}.
	 */
	@Override
	public boolean onCommand(String command, Player activeChar)
	{
		if (command.contains("clear"))
		{
			final int activeCharX = activeChar.getX();
			final int activeCharY = activeChar.getY();
			final ExServerPrimitive exsp = new ExServerPrimitive("DebugRegion", activeCharX, activeCharY, -16000);
			exsp.addLine(Color.BLACK, activeCharX, activeCharY, -16000, activeCharX, activeCharY, -16000);
			activeChar.sendPacket(exsp);
		}
		else
		{
			final WorldRegion region = activeChar.getWorldRegion();
			if (region != null)
			{
				final ExServerPrimitive exsp = new ExServerPrimitive("DebugRegion", activeChar.getX(), activeChar.getY(), -16000);
				final int z = activeChar.getZ();
				
				for (WorldRegion wr : region.getSurroundingRegions())
				{
					// Calculate region boundaries.
					final int regionX = wr.getRegionX();
					final int regionY = wr.getRegionY();
					
					// Convert region coordinates to world coordinates.
					final int minX = ((regionX - World.OFFSET_X) << World.SHIFT_BY);
					final int maxX = minX + (1 << World.SHIFT_BY);
					final int minY = ((regionY - World.OFFSET_Y) << World.SHIFT_BY);
					final int maxY = minY + (1 << World.SHIFT_BY);
					
					// Determine color - highlight current region differently.
					final Color color = (wr == region) ? Color.ORANGE : Color.GREEN;
					
					// Draw region rectangle at the player height.
					exsp.addLine(color, minX, minY, z, maxX, minY, z);
					exsp.addLine(color, maxX, minY, z, maxX, maxY, z);
					exsp.addLine(color, maxX, maxY, z, minX, maxY, z);
					exsp.addLine(color, minX, maxY, z, minX, minY, z);
				}
				
				activeChar.sendPacket(exsp);
			}
		}
		
		return true;
	}
	
	/**
	 * Retrieves the list of all supported admin region commands.<br>
	 * This method returns the internal {@code ADMIN_COMMANDS} array.
	 * @return An array of {@code String} values containing the command names.
	 */
	@Override
	public String[] getCommandList()
	{
		return ADMIN_COMMANDS;
	}
}
