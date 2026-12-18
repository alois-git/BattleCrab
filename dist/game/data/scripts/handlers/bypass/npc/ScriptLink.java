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
package handlers.bypass.npc;

import java.util.ArrayList;
import java.util.Collection;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.logging.Level;

import org.l2jmobius.gameserver.data.xml.NpcData;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.templates.NpcTemplate;
import org.l2jmobius.gameserver.handler.IBypassHandler;
import org.l2jmobius.gameserver.managers.ScriptManager;
import org.l2jmobius.gameserver.mechanics.events.EventType;
import org.l2jmobius.gameserver.mechanics.events.listeners.AbstractEventListener;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.serverpackets.ActionFailed;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;

/**
 * This class handles the logic for linking NPC bypasses to specific scripts.<br>
 * It ensures that when a player interacts with an {@code Npc}, the correct script or quest is triggered.
 */
public class ScriptLink implements IBypassHandler
{
	private static final int TO_LEAD_AND_BE_LED = 118;
	private static final int THE_LEADER_AND_THE_FOLLOWER = 123;
	private static final String[] COMMANDS =
	{
		"Script"
	};
	
	/**
	 * Handles the execution of a specific command sent by a {@code Player}.<br>
	 * This method parses the {@code command} string to trigger quest windows or script events.
	 * @param command The raw command string received from the player.
	 * @param player The {@code Player} instance who initiated the command.
	 * @param target The {@code Creature} being interacted with during the command.
	 * @return Always returns {@code true}.
	 */
	@Override
	public boolean onCommand(String command, Player player, Creature target)
	{
		String scriptName = "";
		
		try
		{
			scriptName = command.substring(6).trim();
		}
		catch (IndexOutOfBoundsException ioobe)
		{
			// Handled below.
		}
		
		if (scriptName.isEmpty())
		{
			showQuestWindow(player, target.asNpc());
		}
		else
		{
			final int scriptNameEnd = scriptName.indexOf(' ');
			if (scriptNameEnd == -1)
			{
				showQuestWindow(player, target.asNpc(), scriptName);
			}
			else
			{
				player.processScriptEvent(scriptName.substring(0, scriptNameEnd), scriptName.substring(scriptNameEnd).trim());
			}
		}
		
		return true;
	}
	
	/**
	 * Displays a window for the {@code Player} to choose from multiple quests.<br>
	 * It builds an HTML list based on the provided {@code Collection} of {@code Quest} objects.<br>
	 * The window shows quest descriptions and their current progress states.
	 * @param player The {@code Player} who will see the quest selection window.
	 * @param npc The {@code Npc} that triggered the quest choice.
	 * @param quests The collection of {@code Quest} objects to display in the list.
	 */
	private static void showQuestChooseWindow(Player player, Npc npc, Collection<Quest> quests)
	{
		final StringBuilder sb = new StringBuilder(128);
		sb.append("<html><body>");
		String state = "";
		int questId = -1;
		for (Quest quest : quests)
		{
			if (quest == null)
			{
				continue;
			}
			
			final QuestState qs = player.getQuestState(quest.getName());
			if ((qs == null) || qs.isCreated())
			{
				state = "";
			}
			else if (qs.isStarted())
			{
				state = " (In Progress)";
			}
			else if (qs.isCompleted())
			{
				state = " (Done)";
			}
			
			sb.append("<a action=\"bypass npc_" + npc.getObjectId() + "_Script " + quest.getName() + "\">");
			sb.append('[');
			
			if (quest.isCustomQuest())
			{
				sb.append(quest.getPath() + state);
			}
			else
			{
				sb.append(quest.getDescription());
				sb.append(state);
			}
			sb.append("]</a><br>");
			
			if ((player.getApprentice() > 0) && (World.getPlayer(player.getApprentice()) != null))
			{
				questId = quest.getId();
				
				if (questId == TO_LEAD_AND_BE_LED)
				{
					sb.append("<a action=\"bypass Script Q00118_ToLeadAndBeLed sponsor\">[" + quest.getDescription() + state + " (Sponsor)]</a><br>");
				}
				else if (questId == THE_LEADER_AND_THE_FOLLOWER)
				{
					sb.append("<a action=\"bypass Script Q00123_TheLeaderAndTheFollower sponsor\">[" + quest.getDescription() + state + " (Sponsor)]</a><br>");
				}
			}
		}
		
		sb.append("</body></html>");
		
		// Send a Server->Client packet NpcHtmlMessage to the Player in order to display the message of the Npc.
		npc.insertObjectIdAndShowChatWindow(player, sb.toString());
	}
	
	/**
	 * Displays a specific quest window for a {@code Player} when interacting with an {@code Npc}.<br>
	 * This method checks the player's inventory weight and active quest count before showing content.<br>
	 * If the quest is not found, it displays a default "no quests" message.
	 * @param player The {@code Player} who will view the quest window.
	 * @param npc The {@code Npc} that triggered the interaction.
	 * @param questId The unique identifier of the quest to display.
	 */
	public static void showQuestWindow(Player player, Npc npc, String questId)
	{
		String content = null;
		
		final Quest q = ScriptManager.getInstance().getScript(questId);
		
		// Get the state of the selected quest.
		final QuestState qs = player.getQuestState(questId);
		if (q != null)
		{
			final int qId = q.getId();
			if (((qId >= 1) && (qId < 20000)) && ((player.getWeightPenalty() >= 3) || !player.isInventoryUnder90(true)))
			{
				player.sendPacket(SystemMessageId.PROGRESS_IN_A_QUEST_IS_POSSIBLE_ONLY_WHEN_YOUR_INVENTORY_S_WEIGHT_AND_VOLUME_ARE_LESS_THAN_80_PERCENT_OF_CAPACITY);
				return;
			}
			
			if ((qs == null) && (qId >= 1) && (qId < 20000) && (player.getAllActiveQuests().size() > 25))
			{
				final NpcHtmlMessage html = new NpcHtmlMessage(npc.getObjectId());
				html.setFile(player, "data/html/fullquest.html");
				player.sendPacket(html);
				return;
			}
			
			q.notifyTalk(npc, player);
		}
		else
		{
			content = Quest.getNoQuestMsg(player); // no quests found
		}
		
		// Send a Server->Client packet NpcHtmlMessage to the Player in order to display the message of the Npc.
		if (content != null)
		{
			npc.insertObjectIdAndShowChatWindow(player, content);
		}
		
		// Send a Server->Client ActionFailed to the Player in order to avoid that the client wait another packet.
		player.sendPacket(ActionFailed.STATIC_PACKET);
	}
	
	/**
	 * Retrieves the quest states for a specific NPC that a player can talk to.<br>
	 * This method checks the {@code NpcTemplate} for relevant listeners.<br>
	 * It returns a list of active {@code QuestState} objects for those quests.
	 * @param player The {@code Player} who is interacting with the NPC.
	 * @param npcId The unique identifier of the NPC.
	 * @return A {@code List} of {@code QuestState} objects to be updated.
	 */
	private static List<QuestState> getQuestsForTalk(Player player, int npcId)
	{
		// Create a QuestState table that will contain all QuestState to modify
		final List<QuestState> states = new ArrayList<>();
		final NpcTemplate template = NpcData.getInstance().getTemplate(npcId);
		if (template == null)
		{
			LOGGER.log(Level.WARNING, ScriptLink.class.getSimpleName() + ": " + player.getName() + " requested quests for talk on non existing npc " + npcId);
			return states;
		}
		
		// Go through the QuestState of the Player quests
		for (AbstractEventListener listener : template.getListeners(EventType.ON_NPC_TALK))
		{
			if (listener.getOwner() instanceof Quest)
			{
				final Quest quest = (Quest) listener.getOwner();
				
				// Copy the current Player QuestState in the QuestState table
				final QuestState qs = player.getQuestState(quest.getName());
				if (qs != null)
				{
					states.add(qs);
				}
			}
		}
		
		// Return a table containing all QuestState to modify
		return states;
	}
	
	/**
	 * Displays the quest window for a specific player and NPC.<br>
	 * This method checks which quests are available for the {@code Player}.<br>
	 * It handles showing a single quest, multiple choices, or an empty window.
	 * @param player The {@code Player} who will see the quest window.
	 * @param npc The {@code Npc} that triggered the quest interaction.
	 */
	public static void showQuestWindow(Player player, Npc npc)
	{
		boolean conditionMeet = false;
		final Set<Quest> options = new HashSet<>();
		for (QuestState state : getQuestsForTalk(player, npc.getId()))
		{
			final Quest quest = state.getQuest();
			if (quest == null)
			{
				LOGGER.log(Level.WARNING, player + " Requested incorrect quest state for non existing quest: " + state.getQuestName());
				continue;
			}
			
			final int questId = quest.getId();
			if ((questId > 0) && (questId < 20000))
			{
				options.add(quest);
				if (quest.canStartQuest(player))
				{
					conditionMeet = true;
				}
			}
		}
		
		for (AbstractEventListener listener : npc.getListeners(EventType.ON_NPC_QUEST_START))
		{
			if (listener.getOwner() instanceof Quest)
			{
				final Quest quest = (Quest) listener.getOwner();
				final int questId = quest.getId();
				if ((questId > 0) && (questId < 20000))
				{
					options.add(quest);
					if (quest.canStartQuest(player))
					{
						conditionMeet = true;
					}
				}
			}
		}
		
		if (!conditionMeet)
		{
			showQuestWindow(player, npc, "");
		}
		else if ((options.size() > 1) || ((player.getApprentice() > 0) && (World.getPlayer(player.getApprentice()) != null) && options.stream().anyMatch(q -> q.getId() == TO_LEAD_AND_BE_LED)))
		{
			showQuestChooseWindow(player, npc, options);
		}
		else if (options.size() == 1)
		{
			showQuestWindow(player, npc, options.stream().findFirst().get().getName());
		}
		else
		{
			showQuestWindow(player, npc, "");
		}
	}
	
	/**
	 * Retrieves the list of valid commands for this handler.<br>
	 * These commands are used to trigger specific actions.
	 * @return an array of {@code String} containing all available commands.
	 */
	@Override
	public String[] getCommandList()
	{
		return COMMANDS;
	}
}
