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
package ai.others.Abercrombie;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * This class defines the artificial intelligence for the NPC {@code Abercrombie}.<br>
 * It handles the behavior of the Mercenary Supplier.
 * @author Zoey76
 */
public class Abercrombie extends Script
{
	// NPC
	private static final int ABERCROMBIE = 31555;
	
	// Items
	private static final int GOLDEN_RAM_BADGE_RECRUIT = 7246;
	private static final int GOLDEN_RAM_BADGE_SOLDIER = 7247;
	
	/**
	 * Constructs a new {@code Abercrombie} instance.<br>
	 * This constructor initializes the script with the correct talk ID.
	 */
	public Abercrombie()
	{
		addFirstTalkId(ABERCROMBIE);
	}
	
	/**
	 * Determines the correct dialogue to show when a player talks to this NPC for the first time.<br>
	 * It checks if the {@code Player} has specific quest items.<br>
	 * The method returns the filename of the HTML text to display.
	 * @param npc The {@code Npc} instance that is being interacted with.
	 * @param player The {@code Player} instance who initiated the conversation.
	 * @return A {@code String} representing the name of the HTML file to be displayed.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		final String htmltext;
		if (hasQuestItems(player, GOLDEN_RAM_BADGE_SOLDIER))
		{
			htmltext = "31555-07.html";
		}
		else if (hasQuestItems(player, GOLDEN_RAM_BADGE_RECRUIT))
		{
			htmltext = "31555-01.html";
		}
		else
		{
			htmltext = "31555-09.html";
		}
		
		return htmltext;
	}
	
	/**
	 * This is the entry point for the {@code Abercrombie} class.<br>
	 * It initializes a new instance of the script.
	 * @param args Command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new Abercrombie();
	}
}
