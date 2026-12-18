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
package ai.others.VillageMaster.DwarfBlacksmithChange2;

import org.l2jmobius.gameserver.data.enums.CategoryType;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.enums.player.PlayerClass;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * This class handles the AI logic for the dwarf class transfer system.<br>
 * It manages the transition process when a player changes their character class.
 * @author Adry_85, Mobius
 */
public class DwarfBlacksmithChange2 extends Script
{
	// NPCs
	private static int[] NPCS =
	{
		30512, // Kusto
		30677, // Flutter
		30687, // Vergara
		30847, // Ferris
		30897, // Roman
		31272, // Noel
		31317, // Lombert
		31961, // Newyear
	};
	
	// Items
	private static final int SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE = 8870;
	private static final int MARK_OF_MAESTRO = 2867; // proof11z
	private static final int MARK_OF_GUILDSMAN = 3119; // proof11x
	private static final int MARK_OF_PROSPERITY = 3238; // proof11y
	
	// Class
	private static final int WARSMITH = 57;
	
	/**
	 * This is the private constructor for {@code DwarfBlacksmithChange2}.<br>
	 * It initializes the script by registering NPCs and talk IDs.<br>
	 * It sets up the necessary data for the class transfer AI.
	 */
	private DwarfBlacksmithChange2()
	{
		addStartNpc(NPCS);
		addTalkId(NPCS);
	}
	
	/**
	 * Handles specific events triggered by the NPC.<br>
	 * It processes dialogue and class change requests.
	 * @param event The unique identifier for the current event or request.
	 * @param npc The {@code Npc} entity triggering the event.
	 * @param player The {@code Player} entity interacting with the NPC.
	 * @return A {@code String} containing the HTML text to display.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		String htmltext = null;
		switch (event)
		{
			case "30512-03.htm": // master_lv3_black006fa
			case "30512-04.htm": // master_lv3_black007fa
			case "30512-05.htm": // master_lv3_black007fat
			{
				htmltext = event;
				break;
			}
			case "57":
			{
				htmltext = ClassChangeRequested(player, Integer.parseInt(event));
				break;
			}
		}
		
		return htmltext;
	}
	
	/**
	 * Handles the logic for a player requesting a class change.<br>
	 * It checks requirements like level and specific quest items.<br>
	 * If successful, it updates the player's class and returns the correct HTML file.
	 * @param player The {@code Player} object of the user making the request.
	 * @param classId The {@code int} ID of the target class requested by the player.
	 * @return A {@code String} representing the path to the HTML message to display.
	 */
	private String ClassChangeRequested(Player player, int classId)
	{
		String htmltext = null;
		if (player.isInCategory(CategoryType.THIRD_CLASS_GROUP))
		{
			htmltext = "30512-08.htm"; // fnYouAreThirdClass
		}
		else if ((classId == WARSMITH) && (player.getPlayerClass() == PlayerClass.ARTISAN))
		{
			if (player.getLevel() < 40)
			{
				if (hasQuestItems(player, MARK_OF_GUILDSMAN, MARK_OF_PROSPERITY, MARK_OF_MAESTRO))
				{
					htmltext = "30512-09.htm"; // fnLowLevel11
				}
				else
				{
					htmltext = "30512-10.htm"; // fnLowLevelNoProof11
				}
			}
			else if (hasQuestItems(player, MARK_OF_GUILDSMAN, MARK_OF_PROSPERITY, MARK_OF_MAESTRO))
			{
				takeItems(player, -1, MARK_OF_GUILDSMAN, MARK_OF_PROSPERITY, MARK_OF_MAESTRO);
				player.setPlayerClass(WARSMITH);
				player.setBaseClass(WARSMITH);
				
				// SystemMessage and cast skill is done by setClassId.
				player.broadcastUserInfo();
				giveItems(player, SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE, 15);
				htmltext = "30512-11.htm"; // fnAfterClassChange11
			}
			else
			{
				htmltext = "30512-12.htm"; // fnNoProof11
			}
		}
		
		return htmltext;
	}
	
	/**
	 * Handles the initial interaction between a {@code Player} and an {@code Npc}.<br>
	 * This method determines which HTML file to display based on the player's class category.
	 * @param npc The {@code Npc} entity that is being interacted with.
	 * @param player The {@code Player} entity who initiated the conversation.
	 * @return A {@code String} representing the name of the HTML file to display.
	 */
	@Override
	public String onTalk(Npc npc, Player player)
	{
		String htmltext = null;
		if (player.isInCategory(CategoryType.FOURTH_CLASS_GROUP))
		{
			htmltext = "30512-01.htm"; // fnYouAreFourthClass
		}
		else if (player.isInCategory(CategoryType.WARSMITH_GROUP))
		{
			final PlayerClass playerClass = player.getPlayerClass();
			if ((playerClass == PlayerClass.ARTISAN) || (playerClass == PlayerClass.WARSMITH))
			{
				htmltext = "30512-02.htm"; // fnClassList1
			}
			else
			{
				htmltext = "30512-06.htm"; // fnYouAreFirstClass
			}
		}
		else
		{
			htmltext = "30512-07.htm"; // fnClassMismatch
		}
		
		return htmltext;
	}
	
	/**
	 * This is the entry point for the {@code DwarfBlacksmithChange2} class.<br>
	 * It initializes a new instance of the script to start the program.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new DwarfBlacksmithChange2();
	}
}
