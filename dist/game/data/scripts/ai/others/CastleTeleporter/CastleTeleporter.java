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
package ai.others.CastleTeleporter;

import org.l2jmobius.gameserver.data.xml.MapRegionData;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.siege.Siege;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.network.serverpackets.NpcSay;

/**
 * This class handles the artificial intelligence for the {@code CastleTeleporter} NPC.<br>
 * It manages the logic required to teleport players between different castle locations.
 * @author malyelfik
 */
public class CastleTeleporter extends Script
{
	// Teleporter IDs
	private static final int[] NPCS =
	{
		35095, // Mass Gatekeeper (Gludio)
		35137, // Mass Gatekeeper (Dion)
		35179, // Mass Gatekeeper (Giran)
		35221, // Mass Gatekeeper (Oren)
		35266, // Mass Gatekeeper (Aden)
		35311, // Mass Gatekeeper (Innadril)
		35355, // Mass Gatekeeper (Goddard)
		35502, // Mass Gatekeeper (Rune)
		35547, // Mass Gatekeeper (Schuttgart)
	};
	
	/**
	 * Private constructor for the {@code CastleTeleporter} class.<br>
	 * This constructor initializes the NPC IDs and talk IDs required for the script.
	 */
	private CastleTeleporter()
	{
		addStartNpc(NPCS);
		addTalkId(NPCS);
		addFirstTalkId(NPCS);
	}
	
	/**
	 * Handles specific events for the {@code CastleTeleporter} script.<br>
	 * It processes teleport requests and mass teleportation logic based on the event string.
	 * @param event The name of the event to trigger.
	 * @param npc The {@code Npc} instance involved in the event.
	 * @param player The {@code Player} instance interacting with the NPC.
	 * @return The resulting event string or the result of the super class method.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		if (event.equalsIgnoreCase("TELEPORT_START"))
		{
			if (npc.isScriptValue(0))
			{
				final Siege siege = npc.getCastle().getSiege();
				final int time = (siege.isInProgress() && (siege.getControlTowerCount() == 0)) ? 480000 : 30000;
				startScriptTimer("TELEPORT_EXECUTE", time, npc);
				npc.setScriptValue(1);
			}
			
			return "teleporter-03.html";
		}
		
		return null;
	}
	
	/**
	 * Handles the teleport timer, moving everyone in the room inside the castle.
	 * @param event The name of the timer.
	 * @param npc The mass teleporter.
	 * @param player The {@code Player} instance involved in the event.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if (event.equalsIgnoreCase("TELEPORT_EXECUTE"))
		{
			final int region = MapRegionData.getInstance().getMapRegionLocId(npc.getX(), npc.getY());
			final NpcSay msg = new NpcSay(npc, ChatType.NPC_SHOUT, "The defenders of " + npc.getCastle().getName() + " castle will be teleported to the inner castle.");
			npc.getCastle().oustAllPlayers();
			npc.setScriptValue(0);
			
			// TODO: Is it possible to get all the players for that region, instead of all players?
			for (Player pl : World.getPlayers())
			{
				if (region == MapRegionData.getInstance().getMapRegionLocId(pl))
				{
					pl.sendPacket(msg);
				}
			}
		}
	}
	
	/**
	 * Determines the correct HTML file to display when a player talks to an {@code Npc} for the first time.<br>
	 * This method checks if the {@code Npc} is a mass teleporter or if the {@code Player} is a defender.<br>
	 * It returns the filename based on the current siege state and ownership permissions.
	 * @param npc The {@code Npc} entity being interacted with.
	 * @param player The {@code Player} entity initiating the conversation.
	 * @return A {@code String} representing the name of the HTML file to be displayed.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		final Siege siege = npc.getCastle().getSiege();
		return npc.isScriptValue(0) ? (siege.isInProgress() && (siege.getControlTowerCount() == 0)) ? "teleporter-02.html" : "teleporter-01.html" : "teleporter-03.html";
	}
	
	/**
	 * This is the main entry point for the {@code CastleTeleporter} class.<br>
	 * It initializes a new instance of the script to start the program.
	 * @param args Command line arguments passed during startup.
	 */
	public static void main(String[] args)
	{
		new CastleTeleporter();
	}
}
