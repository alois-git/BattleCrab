/*
 * This file is part of the L2J Mobius project.
 * 
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 * 
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU
 * General Public License for more details.
 * 
 * You should have received a copy of the GNU General Public License
 * along with this program. If not, see <http://www.gnu.org/licenses/>.
 */
package ai.areas.PaganTemple.PaganTeleporters;

import java.util.HashMap;
import java.util.Map;

import org.l2jmobius.gameserver.data.xml.DoorData;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * Handles the artificial intelligence for teleporters within the Pagan Temple area.<br>
 * This {@code ClassName} manages how NPCs interact with teleportation mechanics.
 * @author Plim
 */
public class PaganTeleporters extends Script
{
	// NPCs
	private static final int TRIOLS_MIRROR_1 = 32039;
	private static final int TRIOLS_MIRROR_2 = 32040;
	
	// Locations
	private static final Map<Integer, Location> TRIOLS_LOCS = new HashMap<>();
	static
	{
		TRIOLS_LOCS.put(TRIOLS_MIRROR_1, new Location(-12766, -35840, -10856));
		TRIOLS_LOCS.put(TRIOLS_MIRROR_2, new Location(36640, -51218, 718));
	}
	// @formatter:off
	private static final int[] NPCS =
	{
		32034, 32035, 32036, 32037, 32039, 32040
	};
	// @formatter:on
	
	// Items
	private static final int VISITORS_MARK = 8064;
	private static final int FADED_VISITORS_MARK = 8065;
	private static final int PAGANS_MARK = 8067;
	
	/**
	 * Private constructor for the {@code PaganTeleporters} class.<br>
	 * This constructor initializes the required NPCs and talk IDs.<br>
	 * It sets up the starting conditions for the teleport scripts.
	 */
	private PaganTeleporters()
	{
		addStartNpc(NPCS);
		addTalkId(NPCS);
		addFirstTalkId(TRIOLS_MIRROR_1, TRIOLS_MIRROR_2);
	}
	
	/**
	 * Handles specific events for the Pagan Temple teleporters.<br>
	 * It processes door closing actions based on the provided event name.
	 * @param event The name of the event to trigger.
	 * @param npc The {@code Npc} entity involved in the event.
	 * @param player The {@code Player} entity interacting with the NPC.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case "CLOSE_DOOR_1":
			{
				DoorData.getInstance().getDoor(19160001).closeMe();
				break;
			}
			case "CLOSE_DOOR_2":
			{
				DoorData.getInstance().getDoor(19160010).closeMe();
				DoorData.getInstance().getDoor(19160011).closeMe();
				break;
			}
		}
	}
	
	/**
	 * Handles the logic when a player speaks to an {@code Npc} for the first time.<br>
	 * It checks if the {@code Npc} has a registered teleport location.<br>
	 * If a location exists, it teleports the {@code Player} to that spot.
	 * @param npc The {@code Npc} entity being interacted with.
	 * @param player The {@code Player} who initiated the conversation.
	 * @return An empty {@code String}.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		final int npcId = npc.getId();
		if (TRIOLS_LOCS.containsKey(npcId))
		{
			player.teleToLocation(TRIOLS_LOCS.get(npcId));
		}
		
		return "";
	}
	
	/**
	 * Handles the interaction logic when a {@code Player} talks to an {@code Npc}.<br>
	 * It checks for specific quest items and opens doors based on the NPC ID.
	 * @param npc The {@code Npc} that was interacted with.
	 * @param player The {@code Player} who initiated the conversation.
	 * @return The name of the HTML file to display or the result from the super class.
	 */
	@Override
	public String onTalk(Npc npc, Player player)
	{
		switch (npc.getId())
		{
			case 32034:
			{
				if (!hasAtLeastOneQuestItem(player, VISITORS_MARK, FADED_VISITORS_MARK, PAGANS_MARK))
				{
					return "noItem.htm";
				}
				
				DoorData.getInstance().getDoor(19160001).openMe();
				startScriptTimer("CLOSE_DOOR_1", 10000);
				return "FadedMark.htm";
			}
			case 32035:
			{
				DoorData.getInstance().getDoor(19160001).openMe();
				startScriptTimer("CLOSE_DOOR_1", 10000);
				return "FadedMark.htm";
			}
			case 32036:
			{
				if (!hasQuestItems(player, PAGANS_MARK))
				{
					return "noMark.htm";
				}
				
				DoorData.getInstance().getDoor(19160010).openMe();
				DoorData.getInstance().getDoor(19160011).openMe();
				startScriptTimer("CLOSE_DOOR_2", 10000);
				return "openDoor.htm";
			}
			case 32037:
			{
				DoorData.getInstance().getDoor(19160010).openMe();
				DoorData.getInstance().getDoor(19160011).openMe();
				startScriptTimer("CLOSE_DOOR_2", 10000);
				return "FadedMark.htm";
			}
		}
		
		return super.onTalk(npc, player);
	}
	
	/**
	 * This is the main entry point for the {@code PaganTeleporters} class.<br>
	 * It initializes a new instance of the script to start the logic.
	 * @param args Command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new PaganTeleporters();
	}
}
