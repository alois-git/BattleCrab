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
package ai.others.TownPets;

import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.spawns.Spawn;
import org.l2jmobius.gameserver.geoengine.GeoEngine;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * This class handles the artificial intelligence for town pets.<br>
 * It defines the behaviors and logic for these entities within the game world.
 * @author Mobius
 */
public class TownPets extends Script
{
	// NPCs
	private static final int[] PETS =
	{
		31202, // Maximus
		31203, // Moon Dancer
		31204, // Georgio
		31205, // Katz
		31206, // Ten Ten
		31207, // Sardinia
		31208, // La Grange
		31209, // Misty Rain
		31266, // Kaiser
		31593, // Dorothy
		31606, // Alice de Catrina
		31609, // Aurora the Unicorn
		31625, // Yeti
		31630, // Kaleidos the Unicorn
		31703, // Saint's Follower_a
		31704, // Saint's Follower_b
		31758, // Rafi
		31955, // Ruby
	};
	
	// Misc
	private static final int MOVE_INTERVAL = 5000;
	
	/**
	 * Private constructor for the {@code TownPets} class.<br>
	 * This constructor initializes the script by registering spawn IDs.<br>
	 * It ensures that all required pets are loaded into the system.
	 */
	private TownPets()
	{
		addSpawnId(PETS);
	}
	
	/**
	 * Handles specific events for town pets.<br>
	 * This method manages the movement logic when a {@code move} event occurs.<br>
	 * It calculates a new random location and updates the NPC's intention.
	 * @param event The name of the event to process.
	 * @param npc The {@code Npc} instance triggering the event.
	 * @param player The {@code Player} associated with the action.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if ((npc != null) && npc.isSpawned() && event.equals("move"))
		{
			if (npc.getWorldRegion().isActive())
			{
				final Spawn spawn = npc.getSpawn();
				final int locX = spawn.getX() + getRandom(-50, 50);
				final int locY = spawn.getY() + getRandom(-50, 50);
				final int npcZ = npc.getZ();
				final Location moveLocation = GeoEngine.getInstance().getValidLocation(npc.getX(), npc.getY(), npcZ, locX, locY, npcZ, npc.getInstanceWorld());
				if (npc.calculateDistance3D(moveLocation) > 20)
				{
					npc.getAI().setIntentionMoveTo(moveLocation);
				}
				
				startScriptTimer("move", MOVE_INTERVAL, npc);
			}
			else
			{
				startScriptTimer("move", MOVE_INTERVAL * 3, npc);
			}
		}
	}
	
	/**
	 * This method is called when an {@code Npc} is first created.<br>
	 * It sets the NPC to a running state.<br>
	 * It starts a movement timer for the NPC.
	 * @param npc The {@code Npc} instance that was just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		npc.setRunning();
		startScriptTimer("move", MOVE_INTERVAL, npc);
	}
	
	/**
	 * This is the main entry point for the {@code TownPets} class.<br>
	 * It initializes a new instance of the {@code TownPets} script.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new TownPets();
	}
}
