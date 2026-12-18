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
package custom.NoblessMaster;

import org.l2jmobius.gameserver.config.custom.NoblessMasterConfig;
import org.l2jmobius.gameserver.data.xml.ItemData;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.QuestSound;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * This class handles the logic for the {@code NoblessMaster} NPC script.<br>
 * It manages interactions between players and the master to facilitate specific quest objectives.
 * @author Mobius
 */
public class NoblessMaster extends Script
{
	// Item
	private static final int NOBLESS_TIARA = 7694;
	
	/**
	 * Private constructor for the {@code NoblessMaster} class.<br>
	 * This constructor initializes the NPC IDs and talk IDs from {@code NoblessMasterConfig}.<br>
	 * It prevents other classes from creating new instances of this script.
	 */
	private NoblessMaster()
	{
		addStartNpc(NoblessMasterConfig.NOBLESS_MASTER_NPCID);
		addTalkId(NoblessMasterConfig.NOBLESS_MASTER_NPCID);
		addFirstTalkId(NoblessMasterConfig.NOBLESS_MASTER_NPCID);
	}
	
	/**
	 * Handles specific events for the {@code NoblessMaster} script.<br>
	 * It checks player requirements and grants nobility status.
	 * @param event The name of the event to trigger.
	 * @param npc The {@code Npc} interacting with the player.
	 * @param player The {@code Player} performing the action.
	 * @return The filename of the HTML response or {@code null}.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		if (!NoblessMasterConfig.NOBLESS_MASTER_ENABLED)
		{
			return null;
		}
		
		switch (event)
		{
			case "noblesse":
			{
				if (player.isNoble())
				{
					return "1003000-3.htm";
				}
				
				if (player.getLevel() < NoblessMasterConfig.NOBLESS_MASTER_LEVEL_REQUIREMENT)
				{
					return "1003000-2.htm";
				}
				
				if (NoblessMasterConfig.NOBLESS_MASTER_ITEM_COUNT > 0)
				{
					if (getQuestItemsCount(player, NoblessMasterConfig.NOBLESS_MASTER_ITEM_ID) < NoblessMasterConfig.NOBLESS_MASTER_ITEM_COUNT)
					{
						player.sendMessage(NoblessMasterConfig.NOBLESS_MASTER_ITEM_COUNT + " unit(s) of the item " + ItemData.getInstance().getTemplate(NoblessMasterConfig.NOBLESS_MASTER_ITEM_ID).getName() + " is/are required.");
						return "1003000-4.htm";
					}
					
					takeItems(player, NoblessMasterConfig.NOBLESS_MASTER_ITEM_ID, NoblessMasterConfig.NOBLESS_MASTER_ITEM_COUNT);
				}
				
				if (NoblessMasterConfig.NOBLESS_MASTER_REWARD_TIARA)
				{
					giveItems(player, NOBLESS_TIARA, 1);
				}
				
				player.setNoble(true);
				player.sendPacket(QuestSound.ITEMSOUND_QUEST_FINISH.getPacket());
				return "1003000-1.htm";
			}
		}
		
		return null;
	}
	
	/**
	 * Handles the initial interaction between a {@code Player} and an {@code Npc}.<br>
	 * This method determines which dialogue file to display first.
	 * @param npc The {@code Npc} entity being interacted with.
	 * @param player The {@code Player} initiating the conversation.
	 * @return The name of the HTML file to be displayed.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		return "1003000.htm";
	}
	
	/**
	 * This is the entry point for the {@code NoblessMaster} class.<br>
	 * It initializes a new instance of the script.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new NoblessMaster();
	}
}