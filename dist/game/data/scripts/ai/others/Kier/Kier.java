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
package ai.others.Kier;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.script.Script;

import quests.Q00115_TheOtherSideOfTruth.Q00115_TheOtherSideOfTruth;

/**
 * This class handles the artificial intelligence for the {@code Kier} NPC.<br>
 * It defines the behaviors and logic for this specific character within the game world.
 * @author Adry_85
 * @since 2.6.0.0
 */
public class Kier extends Script
{
	// NPC
	private static final int KIER = 32022;
	
	/**
	 * Private constructor for the {@code Kier} class.<br>
	 * This prevents other classes from creating new instances of this script.<br>
	 * It initializes the first talk ID to {@code 32022}.
	 */
	private Kier()
	{
		addFirstTalkId(KIER);
	}
	
	/**
	 * Handles the initial interaction between a {@code Player} and an {@code Npc}.<br>
	 * It determines which dialogue file to display based on the player's quest progress.
	 * @param npc The {@code Npc} entity being interacted with.
	 * @param player The {@code Player} who initiated the conversation.
	 * @return The name of the HTML file containing the dialogue text.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		String htmltext = null;
		final QuestState qs115 = player.getQuestState(Q00115_TheOtherSideOfTruth.class.getSimpleName());
		if (qs115 == null)
		{
			htmltext = "32022-02.html";
		}
		else if (!qs115.isCompleted())
		{
			htmltext = "32022-01.html";
		}
		
		return htmltext;
	}
	
	/**
	 * This is the entry point for the {@code Kier} class.<br>
	 * It initializes a new instance of the {@code Kier} object.
	 * @param args Command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new Kier();
	}
}
