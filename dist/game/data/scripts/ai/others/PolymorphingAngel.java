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
package ai.others;

import java.util.HashMap;
import java.util.Map;

import org.l2jmobius.gameserver.entity.actor.Attackable;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * Handles the logic for spawning a {@code PolymorphingAngel}.<br>
 * This script ensures that when one angel from a set of keys dies, the remaining angel spawns.<br>
 * It manages the lifecycle and appearance of these specific entities.
 */
public class PolymorphingAngel extends Script
{
	private static final Map<Integer, Integer> ANGELSPAWNS = new HashMap<>();
	static
	{
		ANGELSPAWNS.put(20830, 20859);
		ANGELSPAWNS.put(21067, 21068);
		ANGELSPAWNS.put(21062, 21063);
		ANGELSPAWNS.put(20831, 20860);
		ANGELSPAWNS.put(21070, 21071);
	}
	
	/**
	 * This is a private constructor for the {@code PolymorphingAngel} class.<br>
	 * It initializes the script by registering specific NPC IDs to be tracked.<br>
	 * It ensures that the spawning logic is set up when the object is created.
	 */
	private PolymorphingAngel()
	{
		addKillId(ANGELSPAWNS.keySet());
	}
	
	/**
	 * This method is called when an {@code Npc} is killed.<br>
	 * It handles the logic for spawning a new entity based on the death of the current one.
	 * @param npc The {@code Npc} that was just killed.
	 * @param killer The {@code Player} who dealt the killing blow.
	 * @param isSummon A boolean indicating if the kill was from a summon.
	 */
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		final Attackable newNpc = addSpawn(ANGELSPAWNS.get(npc.getId()), npc).asAttackable();
		newNpc.setRunning();
	}
	
	/**
	 * This is the entry point for the {@code PolymorphingAngel} class.<br>
	 * It initializes a new instance of the script to start the logic.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new PolymorphingAngel();
	}
}
