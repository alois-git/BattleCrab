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
package ai.areas.BeastFarm.Tunatun;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.script.Script;

import quests.Q00020_BringUpWithLove.Q00020_BringUpWithLove;

/**
 * This class defines the artificial intelligence for the Beast Herder Tunatun.<br>
 * It handles the specific behaviors and logic for this NPC within the beast farm area.
 * @author Adry_85
 */
public class Tunatun extends Script
{
	// NPC
	private static final int TUNATUN = 31537;
	
	// Item
	private static final int BEAST_HANDLERS_WHIP = 15473;
	
	// Misc
	private static final int MIN_LEVEL = 82;
	
	/**
	 * Private constructor for the {@code Tunatun} class.<br>
	 * This constructor initializes the required NPC and talk IDs.<br>
	 * It prevents other classes from creating new instances of this script.
	 */
	private Tunatun()
	{
		addStartNpc(TUNATUN);
		addFirstTalkId(TUNATUN);
		addTalkId(TUNATUN);
	}
	
	/**
	 * Handles specific events for the Tunatun NPC.<br>
	 * It processes quest logic and item rewards based on player actions.
	 * @param event The name of the event being triggered.
	 * @param npc The {@code Npc} instance involved in the event.
	 * @param player The {@code Player} interacting with the NPC.
	 * @return The HTML text to be displayed to the player.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		if ("Whip".equals(event))
		{
			if (hasQuestItems(player, BEAST_HANDLERS_WHIP))
			{
				return "31537-01.html";
			}
			
			final QuestState qs = player.getQuestState(Q00020_BringUpWithLove.class.getSimpleName());
			final int playerLevel = player.getLevel();
			if ((qs == null) && (playerLevel < MIN_LEVEL))
			{
				return "31537-02.html";
			}
			else if ((qs != null) || (playerLevel >= MIN_LEVEL))
			{
				giveItems(player, BEAST_HANDLERS_WHIP, 1);
				return "31537-03.html";
			}
		}
		
		return event;
	}
	
	/**
	 * This method handles the first interaction between a {@code Player} and an {@code Npc}.<br>
	 * It determines which dialogue file to display based on the NPC's ID.
	 * @param npc The {@code Npc} entity that is being spoken to.
	 * @param player The {@code Player} entity who initiated the conversation.
	 * @return A {@code String} representing the path to the HTML dialogue file.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		return npc.getId() + ".html";
	}
	
	/**
	 * This is the entry point for the {@code Tunatun} class.<br>
	 * It initializes a new instance of the script.
	 * @param args Command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new Tunatun();
	}
}
