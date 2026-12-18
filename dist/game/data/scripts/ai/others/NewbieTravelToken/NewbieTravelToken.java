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
package ai.others.NewbieTravelToken;

import java.util.HashMap;
import java.util.Map;

import org.l2jmobius.commons.util.StringUtil;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.network.SystemMessageId;

/**
 * This class handles the artificial intelligence for the {@code NewbieTravelToken} NPC.<br>
 * It manages the behavior and logic associated with this specific travel token script.
 * @author Plim, Mobius
 */
public class NewbieTravelToken extends Script
{
	// Item
	private static final int NEWBIE_TRAVEL_TOKEN = 8542;
	
	// NPC Id - Teleport Location
	private static final Map<Integer, Location> DATA = new HashMap<>();
	
	/**
	 * Private constructor for the {@code NewbieTravelToken} class.<br>
	 * This method initializes the teleport data map.<br>
	 * It registers all required NPCs and talk IDs.
	 */
	private NewbieTravelToken()
	{
		// Initialize Map
		DATA.put(30600, new Location(9716, 15502, -4500)); // DE
		DATA.put(30601, new Location(115120, -178112, -916)); // DW
		DATA.put(30599, new Location(46890, 51531, -2976)); // EV
		DATA.put(30602, new Location(-45186, -112459, -236)); // OV
		DATA.put(30598, new Location(-84141, 244623, -3729)); // TI
		
		for (int npcId : DATA.keySet())
		{
			addStartNpc(npcId);
			addTalkId(npcId);
		}
	}
	
	/**
	 * Handles specific events for the {@code NewbieTravelToken} script.<br>
	 * It checks if the {@code event} is a valid NPC ID.<br>
	 * If the player has the required item, they are teleported to the location.<br>
	 * Otherwise, the player receives an error message.
	 * @param event The event string, which should be a numeric NPC ID.
	 * @param npc The {@code Npc} instance triggering the event.
	 * @param player The {@code Player} instance interacting with the script.
	 * @return The processed event string or the original input.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		if (StringUtil.isNumeric(event))
		{
			final int npcId = Integer.parseInt(event);
			final Location data = DATA.get(npcId);
			if (data != null)
			{
				if (hasQuestItems(player, NEWBIE_TRAVEL_TOKEN))
				{
					takeItems(player, NEWBIE_TRAVEL_TOKEN, 1);
					player.teleToLocation(data, false);
				}
				else
				{
					player.sendPacket(SystemMessageId.INCORRECT_ITEM_COUNT);
				}
				
				return null;
			}
		}
		
		return event;
	}
	
	/**
	 * Handles the interaction when a {@code Player} talks to an {@code Npc}.<br>
	 * It determines which HTML file to display based on the player's level.<br>
	 * If the level is above 20, it returns "cant-travel.htm".<br>
	 * Otherwise, it returns a filename based on the {@code Npc} ID.
	 * @param npc The {@code Npc} that was interacted with.
	 * @param player The {@code Player} who initiated the talk.
	 * @return A {@code String} representing the name of the HTML file to display.
	 */
	@Override
	public String onTalk(Npc npc, Player player)
	{
		return player.getLevel() > 20 ? "cant-travel.htm" : npc.getId() + ".htm";
	}
	
	/**
	 * This is the entry point for the {@code NewbieTravelToken} class.<br>
	 * It initializes a new instance of the script to start the program.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new NewbieTravelToken();
	}
}
