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
package ai.others.VillageMaster.AllianceMaster;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.network.SystemMessageId;

/**
 * This class handles the logic for the {@code AllianceMaster} NPC script.<br>
 * It manages interactions related to player alliances within the game world.
 * @author UnAfraid, Mobius
 */
public class AllianceMaster extends Script
{
	// @formatter:off
	private static final int[] NPCS =
	{
		30026,30031,30037,30066,30070,30109,30115,30120,30154,30174,
		30175,30176,30187,30191,30195,30288,30289,30290,30297,30358,
		30373,30462,30474,30498,30499,30500,30503,30504,30505,30508,
		30511,30512,30513,30520,30525,30565,30594,30595,30676,30677,
		30681,30685,30687,30689,30694,30699,30704,30845,30847,30849,
		30854,30857,30862,30865,30894,30897,30900,30905,30910,30913,
		31269,31272,31276,31279,31285,31288,31314,31317,31321,31324,
		31326,31328,31331,31334,31336,31755,31958,31961,31965,31968,
		31974,31977,31996,32092,32093,32094,32095,32096,32097,32098,
	};
	// @formatter:on
	
	/**
	 * Private constructor for the {@code AllianceMaster} class.<br>
	 * This constructor initializes the script by registering NPCs and talk IDs.
	 */
	private AllianceMaster()
	{
		addStartNpc(NPCS);
		addTalkId(NPCS);
	}
	
	/**
	 * Handles specific events for the {@code AllianceMaster} script.<br>
	 * It creates and dissolves alliances and checks if a player belongs to a clan before allowing certain actions.
	 * @param event The name of the event being triggered.
	 * @param npc The {@code Npc} entity involved in the event.
	 * @param player The {@code Player} interacting with the script.
	 * @return The name of the HTML file to display or the original event name.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		final String[] commandStr = event.split(" ");
		final String command = commandStr[0];
		if (command.equals("create_ally"))
		{
			final String cmdParams = commandStr.length >= 2 ? commandStr[1] : "";
			if (cmdParams.isEmpty())
			{
				player.sendPacket(SystemMessageId.INCORRECT_ALLIANCE_NAME_PLEASE_TRY_AGAIN);
				return null;
			}
			
			if (player.getClan() == null)
			{
				player.sendPacket(SystemMessageId.ONLY_CLAN_LEADERS_MAY_CREATE_ALLIANCES);
			}
			else
			{
				player.getClan().createAlly(player, cmdParams);
			}
			
			return null;
		}
		
		if (command.equals("dissolve_ally"))
		{
			player.getClan().dissolveAlly(player);
			return null;
		}
		
		if (!"9001-01.htm".equals(event) && (player.getClan() == null))
		{
			return "9001-04.htm";
		}
		
		return event;
	}
	
	/**
	 * Handles the interaction when a player talks to an {@code Npc}.<br>
	 * It returns the path to the dialogue file.
	 * @param npc The {@code Npc} that is being spoken to.
	 * @param talker The {@code Player} who initiated the conversation.
	 * @return A {@code String} representing the name of the HTML file to display.
	 */
	@Override
	public String onTalk(Npc npc, Player talker)
	{
		return "9001-01.htm";
	}
	
	/**
	 * This is the entry point for the {@code AllianceMaster} class.<br>
	 * It initializes a new instance of the {@code AllianceMaster} object.
	 * @param args A list of command line arguments.
	 */
	public static void main(String[] args)
	{
		new AllianceMaster();
	}
}
