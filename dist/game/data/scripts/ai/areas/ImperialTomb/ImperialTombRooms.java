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
package ai.areas.ImperialTomb;

import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

import org.l2jmobius.commons.util.Rnd;
import org.l2jmobius.gameserver.data.xml.SpawnData;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.spawns.NpcSpawnTemplate;
import org.l2jmobius.gameserver.entity.spawns.Spawn;
import org.l2jmobius.gameserver.entity.spawns.SpawnGroup;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * Handles the spawn makers of the {@code Imperial Tomb} rooms that talk to each other, the way the retail makers do.<br>
 * Rooms 05 to 08: the death of the Soldier Scarab of the room fills its hidden batch maker once.<br>
 * Rooms 09 to 11: three sibling makers, every death fills one of the three at random after the delay of the maker of the dead.<br>
 * Rooms 12 to 14: the first maker fills itself for seven deaths, the eighth brings the elite maker, and every elite death fills the first maker again and rearms its seven.<br>
 * Rooms 18 to 20: the Seer of Blood keeps the rest of the room away while it lives and lets it back in when it dies.
 * @author Altur
 */
public class ImperialTombRooms extends Script
{
	// NPCs
	private static final int SOLDIER_SCARAB = 21399; // The unique of rooms 05 to 08.
	private static final int SEER_OF_BLOOD = 21434; // The unique of rooms 18 to 20.
	private static final int[] RANDOM_ROOM_NPCS =
	{
		21400, // Hexa Beetle
		21408, // Royal Guard of Empire
		21409, // Royal Guard of Empire
		21410, // Guardian Scarab
		21411, // Guardian Scarab
	};
	private static final int[] SERIAL_ROOM_NPCS =
	{
		21401, // Hexa Beetle
		21406, // Knight of Empire
		21407, // Knight of Empire
		21416, // Imperial Commander
		21417, // Imperial Commander
		21424, // Ashkenas
		21432, // Chakram Beetle
	};
	
	// Misc
	private static final String MAKER_PREFIX = "godard14_"; // Group names are the retail maker names, godard14_<room>_<maker>.
	private static final String FIRST_MAKER = "_01";
	private static final String SECOND_MAKER = "_02";
	private static final String THIRD_MAKER = "_03";
	private static final String FILL_EVENT = "FILL_";
	private static final int SIBLING_MAKERS = 3;
	private static final int SERIAL_LOOPS = 7;
	private static final int SERIAL_DELAY = 40000;
	private static final int FIRST_MAKER_DELAY = 60000;
	private static final int SECOND_MAKER_DELAY = 45000;
	private static final int THIRD_MAKER_DELAY = 35000;
	private static final String[] UNIQUE_ROOMS =
	{
		"05",
		"06",
		"07",
		"08",
	};
	private static final String[] RANDOM_ROOMS =
	{
		"09",
		"10",
		"11",
	};
	private static final String[] SERIAL_ROOMS =
	{
		"12",
		"13",
		"14",
	};
	private static final String[] SEER_ROOMS =
	{
		"18",
		"19",
		"20",
	};
	
	private final Map<String, Integer> _serialLoops = new ConcurrentHashMap<>();
	
	/**
	 * Private constructor for the {@code ImperialTombRooms} class.<br>
	 * This constructor initializes the script by registering the NPC triggers of the rooms.<br>
	 */
	private ImperialTombRooms()
	{
		addKillId(SOLDIER_SCARAB, SEER_OF_BLOOD);
		addKillId(RANDOM_ROOM_NPCS);
		addKillId(SERIAL_ROOM_NPCS);
		addSpawnId(SEER_OF_BLOOD);
	}
	
	/**
	 * A fill message reaches its maker.
	 * @param event the event name
	 * @param npc the NPC
	 * @param player the player interacting with the NPC
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if (event.startsWith(FILL_EVENT))
		{
			fillGroup(event.substring(FILL_EVENT.length()));
		}
	}
	
	/**
	 * A newborn Seer of Blood sends the rest of its room away.
	 * @param npc The {@code Npc} that has just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		final String room = roomOf(npc, SEER_ROOMS);
		if (room != null)
		{
			despawnGroup(MAKER_PREFIX + room + FIRST_MAKER);
		}
	}
	
	/**
	 * Routes each death to the maker logic of its room.
	 * @param npc the NPC that was killed
	 * @param killer the player who killed the NPC
	 * @param isSummon whether the killer is a summon
	 */
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		final String group = groupName(npc);
		if (group == null)
		{
			// The uniques stand at the first level of their room, outside any group.
			if (npc.getId() == SOLDIER_SCARAB)
			{
				final String room = roomOf(npc, UNIQUE_ROOMS);
				if (room != null)
				{
					fillGroup(MAKER_PREFIX + room + SECOND_MAKER);
				}
			}
			else if (npc.getId() == SEER_OF_BLOOD)
			{
				final String room = roomOf(npc, SEER_ROOMS);
				if (room != null)
				{
					fillGroup(MAKER_PREFIX + room + FIRST_MAKER);
				}
			}
			return;
		}
		
		if (!group.startsWith(MAKER_PREFIX))
		{
			return;
		}
		
		final int makerStart = group.length() - FIRST_MAKER.length();
		final String room = group.substring(MAKER_PREFIX.length(), makerStart);
		final String maker = group.substring(makerStart);
		if (isOneOf(room, RANDOM_ROOMS))
		{
			// The dead asks one of the three siblings to fill up, after the delay of its own maker.
			startScriptTimer(FILL_EVENT + MAKER_PREFIX + room + "_0" + (Rnd.get(SIBLING_MAKERS) + 1), makerDelay(maker));
		}
		else if (isOneOf(room, SERIAL_ROOMS))
		{
			if (maker.equals(FIRST_MAKER))
			{
				final int loops = _serialLoops.getOrDefault(room, SERIAL_LOOPS);
				if (loops > 0)
				{
					_serialLoops.put(room, loops - 1);
					startScriptTimer(FILL_EVENT + group, SERIAL_DELAY);
				}
				else
				{
					startScriptTimer(FILL_EVENT + MAKER_PREFIX + room + SECOND_MAKER, SERIAL_DELAY);
				}
			}
			else
			{
				// An elite death rearms the seven and fills the first maker again.
				_serialLoops.put(room, SERIAL_LOOPS);
				startScriptTimer(FILL_EVENT + MAKER_PREFIX + room + FIRST_MAKER, SERIAL_DELAY);
			}
		}
	}
	
	private static NpcSpawnTemplate spawnEntry(Npc npc)
	{
		final Spawn spawn = npc.getSpawn();
		if (spawn == null)
		{
			return null;
		}
		
		return spawn.getNpcSpawnTemplate();
	}
	
	private static String groupName(Npc npc)
	{
		final NpcSpawnTemplate entry = spawnEntry(npc);
		if (entry == null)
		{
			return null;
		}
		
		final SpawnGroup group = entry.getGroup();
		if (group == null)
		{
			return null;
		}
		
		return group.getName();
	}
	
	/**
	 * The room of a first level npc, read from the name of its spawn template (godard14_2515_NN), when it is one of the given rooms.
	 * @param npc the npc
	 * @param rooms the rooms that count
	 * @return the two digit room, or {@code null}
	 */
	private static String roomOf(Npc npc, String[] rooms)
	{
		final NpcSpawnTemplate entry = spawnEntry(npc);
		if (entry == null)
		{
			return null;
		}
		
		final String name = entry.getSpawnTemplate().getName();
		if (name == null)
		{
			return null;
		}
		
		final int length = name.length();
		if (length < 2)
		{
			return null;
		}
		
		final String room = name.substring(length - 2);
		return isOneOf(room, rooms) ? room : null;
	}
	
	private static boolean isOneOf(String room, String[] rooms)
	{
		for (String candidate : rooms)
		{
			if (candidate.equals(room))
			{
				return true;
			}
		}
		
		return false;
	}
	
	private static int makerDelay(String maker)
	{
		if (maker.equals(SECOND_MAKER))
		{
			return SECOND_MAKER_DELAY;
		}
		
		if (maker.equals(THIRD_MAKER))
		{
			return THIRD_MAKER_DELAY;
		}
		
		return FIRST_MAKER_DELAY;
	}
	
	private static void despawnGroup(String name)
	{
		final SpawnGroup group = SpawnData.getInstance().getSpawnGroupByName(name);
		if (group != null)
		{
			group.despawnAll();
		}
	}
	
	private static void fillGroup(String name)
	{
		final SpawnGroup group = SpawnData.getInstance().getSpawnGroupByName(name);
		if (group == null)
		{
			return;
		}
		
		for (NpcSpawnTemplate entry : group.getSpawns())
		{
			int alive = 0;
			for (Npc spawned : entry.getSpawnedNpcs())
			{
				if (!spawned.isDead())
				{
					alive++;
				}
			}
			
			for (int i = alive; i < entry.getCount(); i++)
			{
				entry.spawnOne(null);
			}
		}
	}
	
	/**
	 * Main entry point for the ImperialTombRooms script.
	 * @param args Command line arguments (unused).
	 */
	public static void main(String[] args)
	{
		new ImperialTombRooms();
	}
}
