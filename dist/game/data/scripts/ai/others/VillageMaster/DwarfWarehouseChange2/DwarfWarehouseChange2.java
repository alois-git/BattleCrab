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
package ai.others.VillageMaster.DwarfWarehouseChange2;

import org.l2jmobius.gameserver.data.enums.CategoryType;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.enums.player.PlayerClass;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * This class handles the AI logic for the Dwarf class transfer system.<br>
 * It manages the transition process when a player changes their character class.
 * @author Adry_85, Mobius
 */
public class DwarfWarehouseChange2 extends Script
{
	// NPCs
	private static int[] NPCS =
	{
		30511, // Gesto
		30676, // Croop
		30685, // Baxt
		30845, // Klump
		30894, // Natools
		31269, // Mona
		31314, // Donal
		31958, // Yasheni
	};
	
	// Items
	private static final int SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE = 8870;
	private static final int MARK_OF_SEARCHER = 2809; // proof11z
	private static final int MARK_OF_GUILDSMAN = 3119; // proof11x
	private static final int MARK_OF_PROSPERITY = 3238; // proof11y
	
	// Class
	private static final int BOUNTY_HUNTER = 55;
	
	/**
	 * Initializes the {@code DwarfWarehouseChange2} script.<br>
	 * Registers the required NPCs and talk IDs for this script.
	 */
	private DwarfWarehouseChange2()
	{
		addStartNpc(NPCS);
		addTalkId(NPCS);
	}
	
	/**
	 * Handles specific events triggered by the NPC.<br>
	 * It returns the appropriate HTML text based on the event type.
	 * @param event The unique identifier for the event or HTML file.
	 * @param npc The {@code Npc} instance triggering the event.
	 * @param player The {@code Player} instance interacting with the NPC.
	 * @return The resulting HTML string to be displayed.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		String htmltext = null;
		switch (event)
		{
			case "30511-03.htm": // master_lv3_ware006fa
			case "30511-04.htm": // master_lv3_ware007fa
			case "30511-05.htm": // master_lv3_ware007fat
			{
				htmltext = event;
				break;
			}
			case "55":
			{
				htmltext = ClassChangeRequested(player, Integer.parseInt(event));
				break;
			}
		}
		
		return htmltext;
	}
	
	/**
	 * Handles the logic for a player requesting a class change.<br>
	 * It checks requirements like level and quest items.<br>
	 * It updates the player's class if all conditions are met.
	 * @param player The {@code Player} object who is making the request.
	 * @param classId The ID of the target class requested by the player.
	 * @return A string containing the path to the HTML file to display to the player.
	 */
	private String ClassChangeRequested(Player player, int classId)
	{
		String htmltext = null;
		if (player.isInCategory(CategoryType.THIRD_CLASS_GROUP))
		{
			htmltext = "30511-08.htm"; // fnYouAreThirdClass
		}
		else if ((classId == BOUNTY_HUNTER) && (player.getPlayerClass() == PlayerClass.SCAVENGER))
		{
			if (player.getLevel() < 40)
			{
				if (hasQuestItems(player, MARK_OF_GUILDSMAN, MARK_OF_PROSPERITY, MARK_OF_SEARCHER))
				{
					htmltext = "30511-09.htm"; // fnLowLevel11
				}
				else
				{
					htmltext = "30511-10.htm"; // fnLowLevelNoProof11
				}
			}
			else if (hasQuestItems(player, MARK_OF_GUILDSMAN, MARK_OF_PROSPERITY, MARK_OF_SEARCHER))
			{
				takeItems(player, -1, MARK_OF_GUILDSMAN, MARK_OF_PROSPERITY, MARK_OF_SEARCHER);
				player.setPlayerClass(BOUNTY_HUNTER);
				player.setBaseClass(BOUNTY_HUNTER);
				
				// SystemMessage and cast skill is done by setClassId.
				player.broadcastUserInfo();
				giveItems(player, SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE, 15);
				htmltext = "30511-11.htm"; // fnAfterClassChange11
			}
			else
			{
				htmltext = "30511-12.htm"; // fnNoProof11
			}
		}
		
		return htmltext;
	}
	
	/**
	 * Handles the initial interaction between a {@code Player} and an {@code Npc}.<br>
	 * This method determines which HTML file to display based on the player's class.<br>
	 * It checks for specific category types like {@code CategoryType.BOUNTY_HUNTER_GROUP}.
	 * @param npc The {@code Npc} entity that is being spoken to.
	 * @param player The {@code Player} entity who is initiating the conversation.
	 * @return A {@code String} representing the name of the HTML file to display.
	 */
	@Override
	public String onTalk(Npc npc, Player player)
	{
		String htmltext = null;
		if (player.isInCategory(CategoryType.FOURTH_CLASS_GROUP) && player.isInCategory(CategoryType.BOUNTY_HUNTER_GROUP))
		{
			htmltext = "30511-01.htm"; // fnYouAreFourthClass
		}
		else if (player.isInCategory(CategoryType.BOUNTY_HUNTER_GROUP))
		{
			final PlayerClass playerClass = player.getPlayerClass();
			if ((playerClass == PlayerClass.SCAVENGER) || (playerClass == PlayerClass.BOUNTY_HUNTER))
			{
				htmltext = "30511-02.htm"; // fnClassList1
			}
			else
			{
				htmltext = "30511-06.htm"; // fnYouAreFirstClass
			}
		}
		else
		{
			htmltext = "30511-07.htm"; // fnClassMismatch
		}
		
		return htmltext;
	}
	
	/**
	 * This is the entry point for the {@code DwarfWarehouseChange2} class.<br>
	 * It initializes a new instance of the script to start the program.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new DwarfWarehouseChange2();
	}
}
