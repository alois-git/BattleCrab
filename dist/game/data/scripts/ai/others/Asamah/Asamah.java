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
package ai.others.Asamah;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.script.Script;

import quests.Q00111_ElrokianHuntersProof.Q00111_ElrokianHuntersProof;

/**
 * This class defines the artificial intelligence behavior for the {@code Asamah} NPC.<br>
 * It handles the logic and actions performed by this specific entity within the game world.
 * @author Adry_85
 * @since 2.6.0.0
 */
public class Asamah extends Script
{
	// NPC
	private static final int ASAMAH = 32115;
	
	/**
	 * Constructs a new {@code Asamah} instance.<br>
	 * This constructor initializes the script and registers the first talk ID.
	 */
	public Asamah()
	{
		addFirstTalkId(ASAMAH);
	}
	
	/**
	 * Handles specific events triggered by the {@code Asamah} script.<br>
	 * It checks if the {@code event} matches certain HTML files.<br>
	 * If a match is found, it returns the filename as text.
	 * @param event The name of the event or HTML file being triggered.
	 * @param npc The {@code Npc} instance involved in the event.
	 * @param player The {@code Player} instance interacting with the NPC.
	 * @return The name of the HTML file if matched, otherwise {@code null}.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		String htmltext = null;
		if (event.equals("32115-03.htm") || event.equals("32115-04.htm"))
		{
			htmltext = event;
		}
		
		return htmltext;
	}
	
	/**
	 * Determines the correct dialogue for a player's first interaction with an {@code Npc}.<br>
	 * It checks if the player has completed the {@code Q00111_ElrokianHuntersProof} quest.<br>
	 * Returns different HTML files based on the quest status.
	 * @param npc The {@code Npc} entity being interacted with.
	 * @param player The {@code Player} initiating the conversation.
	 * @return A {@code String} representing the path to the dialogue file.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		final QuestState qs = player.getQuestState(Q00111_ElrokianHuntersProof.class.getSimpleName());
		return ((qs != null) && (qs.isCompleted())) ? "32115-01.htm" : "32115-02.htm";
	}
	
	/**
	 * This is the entry point for the {@code Asamah} application.<br>
	 * It initializes a new instance of the {@code Asamah} class.
	 * @param args Command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new Asamah();
	}
}
