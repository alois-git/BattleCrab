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
package ai.areas.DwarvenVillage.Toma;

import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * This class defines the AI behavior for the NPC {@code Toma}.<br>
 * It handles specific script logic within the Dwarven Village area.
 * @author Mobius
 */
public class Toma extends Script
{
	// NPC
	private static final int TOMA = 30556;
	
	// Locations
	private static final Location[] LOCATIONS =
	{
		new Location(151680, -174891, -1782),
		new Location(154153, -220105, -3402),
		new Location(178834, -184336, -355, 41400)
	};
	
	// Misc
	private static final int TELEPORT_DELAY = 1800000; // 30 minutes
	private static Npc _toma;
	
	/**
	 * Initializes the {@code Toma} script.<br>
	 * Registers the first talk ID.<br>
	 * Triggers the initial respawn event.<br>
	 * Starts the script timer for teleportation.
	 */
	private Toma()
	{
		addFirstTalkId(TOMA);
		onEvent("RESPAWN_TOMA", null, null);
		startScriptTimer("RESPAWN_TOMA", TELEPORT_DELAY, true);
	}
	
	/**
	 * Handles specific events for the {@code Toma} script.<br>
	 * This method processes logic such as respawning the NPC.
	 * @param event The name of the event to trigger.
	 * @param npc The {@code Npc} instance involved in the event.
	 * @param player The {@code Player} instance interacting with the script.
	 * @return A {@code null} value or a string response.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		if (event.equals("RESPAWN_TOMA"))
		{
			respawnToma();
		}
		
		return null;
	}
	
	/**
	 * Handles the timer events for the {@code Toma} script.<br>
	 * This method processes logic such as respawning the NPC.
	 * @param event The name of the timer event to trigger.
	 * @param npc The {@code Npc} instance involved in the event.
	 * @param player The {@code Player} instance interacting with the script.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if (event.equals("RESPAWN_TOMA"))
		{
			respawnToma();
		}
	}
	
	/**
	 * Respawns the {@code Toma} NPC at a random location.
	 */
	private void respawnToma()
	{
		if (_toma != null)
		{
			_toma.deleteMe();
		}
		
		_toma = addSpawn(TOMA, getRandomEntry(LOCATIONS), false, TELEPORT_DELAY);
	}
	
	/**
	 * This method handles the initial interaction between a {@code Player} and an {@code Npc}.<br>
	 * It returns the name of the HTML file to display.
	 * @param npc The {@code Npc} entity that is being interacted with.
	 * @param player The {@code Player} entity who initiated the conversation.
	 * @return A {@code String} representing the filename of the dialogue window.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		return "30556.htm";
	}
	
	/**
	 * This is the entry point for the {@code Toma} script.<br>
	 * It initializes a new instance of the {@code Toma} class.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new Toma();
	}
}
