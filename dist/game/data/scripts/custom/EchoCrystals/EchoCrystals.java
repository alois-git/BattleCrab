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
package custom.EchoCrystals;

import java.util.HashMap;
import java.util.Map;

import org.l2jmobius.commons.util.StringUtil;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * This class handles the artificial intelligence for {@code EchoCrystals}.<br>
 * It defines the behaviors and logic for these specific entities within the game world.
 * @author Plim
 */
public class EchoCrystals extends Script
{
	private static final int[] NPCs =
	{
		31042,
		31043
	};
	
	private static final int ADENA = 57;
	private static final int COST = 200;
	
	private static final Map<Integer, ScoreData> SCORES = new HashMap<>();
	
	private class ScoreData
	{
		private final int crystalId;
		private final String okMsg;
		private final String noAdenaMsg;
		private final String noScoreMsg;
		
		public ScoreData(int crystalId, String okMsg, String noAdenaMsg, String noScoreMsg)
		{
			super();
			this.crystalId = crystalId;
			this.okMsg = okMsg;
			this.noAdenaMsg = noAdenaMsg;
			this.noScoreMsg = noScoreMsg;
		}
		
		public int getCrystalId()
		{
			return crystalId;
		}
		
		public String getOkMsg()
		{
			return okMsg;
		}
		
		public String getNoAdenaMsg()
		{
			return noAdenaMsg;
		}
		
		public String getNoScoreMsg()
		{
			return noScoreMsg;
		}
	}
	
	/**
	 * Initializes the {@code SCORES} map with data.<br>
	 * Registers the starting NPCs and talk IDs for the script.
	 */
	private EchoCrystals()
	{
		// Initialize Map
		SCORES.put(4410, new ScoreData(4411, "01", "02", "03"));
		SCORES.put(4409, new ScoreData(4412, "04", "05", "06"));
		SCORES.put(4408, new ScoreData(4413, "07", "08", "09"));
		SCORES.put(4420, new ScoreData(4414, "10", "11", "12"));
		SCORES.put(4421, new ScoreData(4415, "13", "14", "15"));
		SCORES.put(4419, new ScoreData(4417, "16", "05", "06"));
		SCORES.put(4418, new ScoreData(4416, "17", "05", "06"));
		
		for (int npc : NPCs)
		{
			addStartNpc(npc);
			addTalkId(npc);
		}
	}
	
	/**
	 * Handles specific events for the Echo Crystals script.<br>
	 * It checks if a player has enough items and currency to receive a crystal.
	 * @param event The numeric score identifier passed from the quest system.
	 * @param npc The {@code Npc} entity triggering the event.
	 * @param player The {@code Player} interacting with the NPC.
	 * @return A string representing the path to the HTML message to display.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		String htmltext = "";
		if (StringUtil.isNumeric(event))
		{
			final int score = Integer.parseInt(event);
			final ScoreData scoreEntry = SCORES.get(score);
			if (scoreEntry != null)
			{
				final int crystal = scoreEntry.getCrystalId();
				final String ok = scoreEntry.getOkMsg();
				final String noadena = scoreEntry.getNoAdenaMsg();
				final String noscore = scoreEntry.getNoScoreMsg();
				final int npcId = npc.getId();
				if (!hasQuestItems(player, score))
				{
					htmltext = npcId + "-" + noscore + ".htm";
				}
				else if (getQuestItemsCount(player, ADENA) < COST)
				{
					htmltext = npcId + "-" + noadena + ".htm";
				}
				else
				{
					takeItems(player, ADENA, COST);
					giveItems(player, crystal, 1);
					htmltext = npcId + "-" + ok + ".htm";
				}
			}
		}
		
		return htmltext;
	}
	
	/**
	 * Handles the interaction when a {@code Player} talks to an {@code Npc}.<br>
	 * This method returns the name of the HTML file to display.
	 * @param npc The {@code Npc} that is being spoken to.
	 * @param player The {@code Player} who initiated the conversation.
	 * @return A {@code String} representing the filename of the dialogue window.
	 */
	@Override
	public String onTalk(Npc npc, Player player)
	{
		return "1.htm";
	}
	
	/**
	 * This is the main entry point for the {@code EchoCrystals} class.<br>
	 * It initializes a new instance of the script.
	 * @param args Command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new EchoCrystals();
	}
}
