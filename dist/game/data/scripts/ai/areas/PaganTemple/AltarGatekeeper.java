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
package ai.areas.PaganTemple;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.network.enums.ChatType;

/**
 * This class handles the door-state announcement for the Pagan Temple altar on the 3rd floor ({@code 32051}).<br>
 * It ensures that only one instance of the {@code AltarGatekeeper} shouts the retail message to prevent chat spam.<br>
 * When the doors open, four instances spawn simultaneously but only the first one triggers the announcement.
 * @author Altur
 */
public class AltarGatekeeper extends Script
{
	private static final int ALTAR_GATEKEEPER = 32051;
	private static final long SHOUT_COOLDOWN = 30_000L;
	
	private static volatile long _lastShoutAt;
	
	/**
	 * Private constructor for the {@code AltarGatekeeper} class.<br>
	 * This prevents other classes from creating new instances of this script.
	 */
	private AltarGatekeeper()
	{
		addSpawnId(ALTAR_GATEKEEPER);
	}
	
	/**
	 * This method is called when an {@code Npc} spawns.<br>
	 * It checks if enough time has passed since the last shout.<br>
	 * If the cooldown has expired, it broadcasts a message to all players.
	 * @param npc The {@code Npc} instance that was just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		final long now = System.currentTimeMillis();
		if ((now - _lastShoutAt) < SHOUT_COOLDOWN)
		{
			return;
		}
		
		_lastShoutAt = now;
		npc.broadcastSay(ChatType.NPC_GENERAL, "The door to the 3rd floor of the altar is now open.");
	}
	
	/**
	 * This is the entry point for the {@code AltarGatekeeper} script.<br>
	 * It initializes a new instance of the {@code AltarGatekeeper} class.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new AltarGatekeeper();
	}
}
