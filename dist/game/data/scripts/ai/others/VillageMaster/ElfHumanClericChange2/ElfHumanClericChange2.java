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
package ai.others.VillageMaster.ElfHumanClericChange2;

import org.l2jmobius.gameserver.data.enums.CategoryType;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.enums.player.PlayerClass;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * This class handles the AI logic for transferring classes between Elf and Human characters.<br>
 * It specifically manages the transition for the {@code Cleric} class.
 * @author Adry_85, Mobius
 */
public class ElfHumanClericChange2 extends Script
{
	// NPCs
	private static int[] NPCS =
	{
		30120, // Maximilian
		30191, // Hollint
		30857, // Orven
		30905, // Squillari
		31279, // Gregory
		31328, // Innocentin
		31968, // Baryl
	};
	
	// Items
	private static final int SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE = 8870;
	private static final int MARK_OF_PILGRIM = 2721; // proof11x, proof12x, proof21x
	private static final int MARK_OF_TRUST = 2734; // proof11y, proof12y
	private static final int MARK_OF_HEALER = 2820; // proof11z, proof21z
	private static final int MARK_OF_REFORMER = 2821; // proof12z
	private static final int MARK_OF_LIFE = 3140; // proof21y
	
	// Classes
	private static final int BISHOP = 16;
	private static final int PROPHET = 17;
	private static final int ELDER = 30;
	
	/**
	 * Private constructor for the {@code ElfHumanClericChange2} class.<br>
	 * It initializes the script by registering NPCs and talk IDs.
	 */
	private ElfHumanClericChange2()
	{
		addStartNpc(NPCS);
		addTalkId(NPCS);
	}
	
	/**
	 * Handles specific events triggered by the script.<br>
	 * It processes HTML text or class change requests based on the {@code event} string.
	 * @param event The unique identifier for the current script event.
	 * @param npc The {@code Npc} entity triggering the event.
	 * @param player The {@code Player} entity interacting with the NPC.
	 * @return A {@code String} containing the HTML text to display or the result of a class change request.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		String htmltext = null;
		switch (event)
		{
			case "30120-02.htm": // master_lv3_hec003h
			case "30120-03.htm": // master_lv3_hec006ha
			case "30120-04.htm": // master_lv3_hec007ha
			case "30120-05.htm": // master_lv3_hec007hat
			case "30120-06.htm": // master_lv3_hec006hb
			case "30120-07.htm": // master_lv3_hec007hb
			case "30120-08.htm": // master_lv3_hec007hbt
			case "30120-10.htm": // master_lv3_hec006ea
			case "30120-11.htm": // master_lv3_hec007ea
			case "30120-12.htm": // master_lv3_hec007eat
			{
				htmltext = event;
				break;
			}
			case "16":
			case "17":
			case "30":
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
	 * If successful, it updates the player's class and removes required items.
	 * @param player The {@code Player} object of the character making the request.
	 * @param classId The integer ID of the target class being requested.
	 * @return A {@code String} containing the HTML text to display to the player.
	 */
	private String ClassChangeRequested(Player player, int classId)
	{
		String htmltext = null;
		if (player.isInCategory(CategoryType.THIRD_CLASS_GROUP))
		{
			htmltext = "30120-15.htm"; // fnYouAreThirdClass
		}
		else if ((classId == BISHOP) && (player.getPlayerClass() == PlayerClass.CLERIC))
		{
			if (player.getLevel() < 40)
			{
				if (hasQuestItems(player, MARK_OF_PILGRIM, MARK_OF_TRUST, MARK_OF_HEALER))
				{
					htmltext = "30120-16.htm"; // fnLowLevel11
				}
				else
				{
					htmltext = "30120-17.htm"; // fnLowLevelNoProof11
				}
			}
			else if (hasQuestItems(player, MARK_OF_PILGRIM, MARK_OF_TRUST, MARK_OF_HEALER))
			{
				takeItems(player, -1, MARK_OF_PILGRIM, MARK_OF_TRUST, MARK_OF_HEALER);
				player.setPlayerClass(BISHOP);
				player.setBaseClass(BISHOP);
				
				// SystemMessage and cast skill is done by setClassId.
				player.broadcastUserInfo();
				giveItems(player, SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE, 15);
				htmltext = "30120-18.htm"; // fnAfterClassChange11
			}
			else
			{
				htmltext = "30120-19.htm"; // fnNoProof11
			}
		}
		else if ((classId == PROPHET) && (player.getPlayerClass() == PlayerClass.CLERIC))
		{
			if (player.getLevel() < 40)
			{
				if (hasQuestItems(player, MARK_OF_PILGRIM, MARK_OF_TRUST, MARK_OF_REFORMER))
				{
					htmltext = "30120-20.htm"; // fnLowLevel12
				}
				else
				{
					htmltext = "30120-21.htm"; // fnLowLevelNoProof12
				}
			}
			else if (hasQuestItems(player, MARK_OF_PILGRIM, MARK_OF_TRUST, MARK_OF_REFORMER))
			{
				takeItems(player, -1, MARK_OF_PILGRIM, MARK_OF_TRUST, MARK_OF_REFORMER);
				player.setPlayerClass(PROPHET);
				player.setBaseClass(PROPHET);
				
				// SystemMessage and cast skill is done by setClassId.
				player.broadcastUserInfo();
				giveItems(player, SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE, 15);
				htmltext = "30120-22.htm"; // fnAfterClassChange12
			}
			else
			{
				htmltext = "30120-23.htm"; // fnNoProof12
			}
		}
		else if ((classId == ELDER) && (player.getPlayerClass() == PlayerClass.ORACLE))
		{
			if (player.getLevel() < 40)
			{
				if (hasQuestItems(player, MARK_OF_PILGRIM, MARK_OF_LIFE, MARK_OF_HEALER))
				{
					htmltext = "30120-24.htm"; // fnLowLevel21
				}
				else
				{
					htmltext = "30120-25.htm"; // fnLowLevelNoProof21
				}
			}
			else if (hasQuestItems(player, MARK_OF_PILGRIM, MARK_OF_LIFE, MARK_OF_HEALER))
			{
				takeItems(player, -1, MARK_OF_PILGRIM, MARK_OF_LIFE, MARK_OF_HEALER);
				player.setPlayerClass(ELDER);
				player.setBaseClass(ELDER);
				
				// SystemMessage and cast skill is done by setClassId.
				player.broadcastUserInfo();
				giveItems(player, SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE, 15);
				htmltext = "30120-26.htm"; // fnAfterClassChange21
			}
			else
			{
				htmltext = "30120-27.htm"; // fnNoProof21
			}
		}
		
		return htmltext;
	}
	
	/**
	 * Handles the interaction when a {@code Player} talks to an {@code Npc}.<br>
	 * It determines which HTML dialogue file to display based on the player's class and category.
	 * @param npc The {@code Npc} that is being spoken to.
	 * @param player The {@code Player} who initiated the conversation.
	 * @return The name of the HTML file to be displayed.
	 */
	@Override
	public String onTalk(Npc npc, Player player)
	{
		String htmltext = null;
		if (player.isInCategory(CategoryType.CLERIC_GROUP) && player.isInCategory(CategoryType.FOURTH_CLASS_GROUP) && (player.isInCategory(CategoryType.HUMAN_CALL_CLASS) || player.isInCategory(CategoryType.ELF_CALL_CLASS)))
		{
			htmltext = "30120-01.htm"; // fnYouAreFourthClass
		}
		else if (player.isInCategory(CategoryType.CLERIC_GROUP) && (player.isInCategory(CategoryType.HUMAN_CALL_CLASS) || player.isInCategory(CategoryType.ELF_CALL_CLASS)))
		{
			final PlayerClass playerClass = player.getPlayerClass();
			switch (playerClass)
			{
				case CLERIC:
				case BISHOP:
				case PROPHET:
				{
					htmltext = "30120-02.htm"; // fnClassList1
					break;
				}
				case ORACLE:
				case ELDER:
				{
					htmltext = "30120-09.htm"; // fnClassList2
					break;
				}
				default:
				{
					htmltext = "30120-13.htm"; // fnYouAreFirstClass
					break;
				}
			}
		}
		else
		{
			htmltext = "30120-14.htm"; // fnClassMismatch
		}
		
		return htmltext;
	}
	
	/**
	 * This is the entry point for the {@code ElfHumanClericChange2} class.<br>
	 * It initializes a new instance of the script to start the program.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new ElfHumanClericChange2();
	}
}
