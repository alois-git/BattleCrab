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
package ai.areas.CrumaTower;

import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * This class handles the artificial intelligence for the {@code CrumaTower} area.<br>
 * It defines specific behaviors and logic for NPCs within this zone.
 * @author Plim, Skache
 */
public class CrumaTower extends Script
{
	// NPC
	private static final int MOZELLA = 30483;
	
	// Locations
	private static final Location TELEPORT_LOC1 = new Location(17776, 113968, -11671);
	private static final Location TELEPORT_LOC2 = new Location(17680, 113968, -11671);
	
	// Misc
	private static final int MAX_LEVEL = 55;
	
	/**
	 * Private constructor for the {@code CrumaTower} class.<br>
	 * This constructor initializes the required NPC IDs and script events.<br>
	 * It prevents other classes from creating new instances of this script.
	 */
	private CrumaTower()
	{
		addFirstTalkId(MOZELLA);
		addStartNpc(MOZELLA);
		addTalkId(MOZELLA);
	}
	
	/**
	 * Handles specific events triggered by the {@code CrumaTower} script.<br>
	 * This method processes logic for interactions between an {@code Npc} and a {@code Player}.<br>
	 * It checks if the {@code event} matches specific criteria to trigger dialogue or timers.
	 * @param event The name of the event being triggered.
	 * @param npc The {@code Npc} instance involved in the event.
	 * @param player The {@code Player} instance involved in the event.
	 * @return The result of the super class method call.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		if (event.equals("ENTER"))
		{
			if (player.getLevel() <= MAX_LEVEL)
			{
				player.teleToLocation(getRandomBoolean() ? TELEPORT_LOC1 : TELEPORT_LOC2);
				return null;
			}
			
			return "30483-1.html"; // Characters who are level 56 and above cannot enter the Cruma Tower.
		}
		
		return null;
	}
	
	/**
	 * This method handles the initial interaction between a {@code Player} and an {@code Npc}.<br>
	 * It determines which dialogue file to display based on the NPC's unique ID.
	 * @param npc The {@code Npc} entity that is being interacted with.
	 * @param player The {@code Player} entity who initiated the conversation.
	 * @return A {@code String} representing the path to the HTML dialogue file.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		return npc.getId() + ".html";
	}
	
	/**
	 * This is the main entry point for the {@code CrumaTower} script.<br>
	 * It initializes a new instance of the {@code CrumaTower} class.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new CrumaTower();
	}
}
