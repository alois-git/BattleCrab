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
package ai.others.VillageMaster.ElfHumanWizardChange2;

import org.l2jmobius.gameserver.data.enums.CategoryType;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.enums.player.PlayerClass;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * This class handles the AI logic for transferring a character from an Elf to a Human class.<br>
 * It specifically manages the transition process for the Wizard class.
 * @author Adry_85, Mobius
 */
public class ElfHumanWizardChange2 extends Script
{
	// NPCs
	private static int[] NPCS =
	{
		30115, // Jurek
		30174, // Arkenias
		30176, // Valleria
		30694, // Scraide
		30854, // Drikiyan
		31331, // Valdis
		31755, // Halaster
		31996, // Javier
	};
	
	// Items
	private static final int SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE = 8870;
	private static final int MARK_OF_SCHOLAR = 2674; // proof11x, proof12x, proof13x, proof21x, proof22x
	private static final int MARK_OF_TRUST = 2734; // proof11y, proof12y, proof13y
	private static final int MARK_OF_MAGUS = 2840; // proof11z, proof21z
	private static final int MARK_OF_WITCHCRAFT = 3307; // proof12z
	private static final int MARK_OF_SUMMONER = 3336; // proof13z, proof22z
	private static final int MARK_OF_LIFE = 3140; // proof21y, proof22y
	// Classes
	private static final int SORCERER = 12;
	private static final int NECROMANCER = 13;
	private static final int WARLOCK = 14;
	private static final int SPELLSINGER = 27;
	private static final int ELEMENTAL_SUMMONER = 28;
	
	/**
	 * Initializes the script with required NPCs.<br>
	 * Registers the NPC IDs for both starting and talking events.
	 */
	private ElfHumanWizardChange2()
	{
		addStartNpc(NPCS);
		addTalkId(NPCS);
	}
	
	/**
	 * Handles specific events triggered by the script.<br>
	 * It processes HTML text for dialogue or handles class change requests.
	 * @param event The identifier of the event being triggered.
	 * @param npc The {@code Npc} entity involved in the interaction.
	 * @param player The {@code Player} entity interacting with the NPC.
	 * @return A {@code String} containing the HTML text to display.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		String htmltext = null;
		switch (event)
		{
			case "30115-02.htm": // master_lv3_hew003h
			case "30115-03.htm": // master_lv3_hew006ha
			case "30115-04.htm": // master_lv3_hew007ha
			case "30115-05.htm": // master_lv3_hew007hat
			case "30115-06.htm": // master_lv3_hew006hb
			case "30115-07.htm": // master_lv3_hew007hb
			case "30115-08.htm": // master_lv3_hew007hbt
			case "30115-09.htm": // master_lv3_hew006hc
			case "30115-10.htm": // master_lv3_hew007hc
			case "30115-11.htm": // master_lv3_hew007hct
			case "30115-12.htm": // master_lv3_hew003e
			case "30115-13.htm": // master_lv3_hew006ea
			case "30115-14.htm": // master_lv3_hew007ea
			case "30115-15.htm": // master_lv3_hew007eat
			case "30115-16.htm": // master_lv3_hew006eb
			case "30115-17.htm": // master_lv3_hew007eb
			case "30115-18.htm": // master_lv3_hew007ebt
			{
				htmltext = event;
				break;
			}
			case "12":
			case "13":
			case "14":
			case "27":
			case "28":
			{
				htmltext = ClassChangeRequested(player, Integer.parseInt(event));
				break;
			}
		}
		
		return htmltext;
	}
	
	/**
	 * Handles the logic for a player requesting a class change.<br>
	 * It checks if the {@code Player} meets level and item requirements.<br>
	 * If successful, it updates the character's class and removes quest items.<br>
	 * Returns the HTML text to display based on the result of the request.
	 * @param player The {@code Player} attempting to change their class.
	 * @param classId The ID of the target class requested by the player.
	 * @return A {@code String} containing the HTML response for the UI.
	 */
	private String ClassChangeRequested(Player player, int classId)
	{
		String htmltext = null;
		if (player.isInCategory(CategoryType.THIRD_CLASS_GROUP))
		{
			htmltext = "30115-21.htm"; // fnYouAreThirdClass
		}
		else if ((classId == SORCERER) && (player.getPlayerClass() == PlayerClass.WIZARD))
		{
			if (player.getLevel() < 40)
			{
				if (hasQuestItems(player, MARK_OF_SCHOLAR, MARK_OF_TRUST, MARK_OF_MAGUS))
				{
					htmltext = "30115-22.htm"; // fnLowLevel11
				}
				else
				{
					htmltext = "30115-23.htm"; // fnLowLevelNoProof11
				}
			}
			else if (hasQuestItems(player, MARK_OF_SCHOLAR, MARK_OF_TRUST, MARK_OF_MAGUS))
			{
				takeItems(player, -1, MARK_OF_SCHOLAR, MARK_OF_TRUST, MARK_OF_MAGUS);
				player.setPlayerClass(SORCERER);
				player.setBaseClass(SORCERER);
				
				// SystemMessage and cast skill is done by setClassId.
				player.broadcastUserInfo();
				giveItems(player, SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE, 15);
				htmltext = "30115-24.htm"; // fnAfterClassChange11
			}
			else
			{
				htmltext = "30115-25.htm"; // fnNoProof11
			}
		}
		else if ((classId == NECROMANCER) && (player.getPlayerClass() == PlayerClass.WIZARD))
		{
			if (player.getLevel() < 40)
			{
				if (hasQuestItems(player, MARK_OF_SCHOLAR, MARK_OF_TRUST, MARK_OF_WITCHCRAFT))
				{
					htmltext = "30115-26.htm"; // fnLowLevel12
				}
				else
				{
					htmltext = "30115-27.htm"; // fnLowLevelNoProof12
				}
			}
			else if (hasQuestItems(player, MARK_OF_SCHOLAR, MARK_OF_TRUST, MARK_OF_WITCHCRAFT))
			{
				takeItems(player, -1, MARK_OF_SCHOLAR, MARK_OF_TRUST, MARK_OF_WITCHCRAFT);
				player.setPlayerClass(NECROMANCER);
				player.setBaseClass(NECROMANCER);
				
				// SystemMessage and cast skill is done by setClassId.
				player.broadcastUserInfo();
				giveItems(player, SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE, 15);
				htmltext = "30115-28.htm"; // fnAfterClassChange12
			}
			else
			{
				htmltext = "30115-29.htm"; // fnNoProof12
			}
		}
		else if ((classId == WARLOCK) && (player.getPlayerClass() == PlayerClass.WIZARD))
		{
			if (player.getLevel() < 40)
			{
				if (hasQuestItems(player, MARK_OF_SCHOLAR, MARK_OF_TRUST, MARK_OF_SUMMONER))
				{
					htmltext = "30115-30.htm"; // fnLowLevel13
				}
				else
				{
					htmltext = "30115-31.htm"; // fnLowLevelNoProof13
				}
			}
			else if (hasQuestItems(player, MARK_OF_SCHOLAR, MARK_OF_TRUST, MARK_OF_SUMMONER))
			{
				takeItems(player, -1, MARK_OF_SCHOLAR, MARK_OF_TRUST, MARK_OF_SUMMONER);
				player.setPlayerClass(WARLOCK);
				player.setBaseClass(WARLOCK);
				
				// SystemMessage and cast skill is done by setClassId.
				player.broadcastUserInfo();
				giveItems(player, SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE, 15);
				htmltext = "30115-32.htm"; // fnAfterClassChange13
			}
			else
			{
				htmltext = "30115-33.htm"; // fnNoProof13
			}
		}
		else if ((classId == SPELLSINGER) && (player.getPlayerClass() == PlayerClass.ELVEN_WIZARD))
		{
			if (player.getLevel() < 40)
			{
				if (hasQuestItems(player, MARK_OF_SCHOLAR, MARK_OF_LIFE, MARK_OF_MAGUS))
				{
					htmltext = "30115-34.htm"; // fnLowLevel21
				}
				else
				{
					htmltext = "30115-35.htm"; // fnLowLevelNoProof21
				}
			}
			else if (hasQuestItems(player, MARK_OF_SCHOLAR, MARK_OF_LIFE, MARK_OF_MAGUS))
			{
				takeItems(player, -1, MARK_OF_SCHOLAR, MARK_OF_LIFE, MARK_OF_MAGUS);
				player.setPlayerClass(SPELLSINGER);
				player.setBaseClass(SPELLSINGER);
				
				// SystemMessage and cast skill is done by setClassId.
				player.broadcastUserInfo();
				giveItems(player, SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE, 15);
				htmltext = "30115-36.htm"; // fnAfterClassChange21
			}
			else
			{
				htmltext = "30115-37.htm"; // fnNoProof21
			}
		}
		else if ((classId == ELEMENTAL_SUMMONER) && (player.getPlayerClass() == PlayerClass.ELVEN_WIZARD))
		{
			if (player.getLevel() < 40)
			{
				if (hasQuestItems(player, MARK_OF_SCHOLAR, MARK_OF_LIFE, MARK_OF_SUMMONER))
				{
					htmltext = "30115-38.htm"; // fnLowLevel22
				}
				else
				{
					htmltext = "30115-39.htm"; // fnLowLevelNoProof22
				}
			}
			else if (hasQuestItems(player, MARK_OF_SCHOLAR, MARK_OF_LIFE, MARK_OF_SUMMONER))
			{
				takeItems(player, -1, MARK_OF_SCHOLAR, MARK_OF_LIFE, MARK_OF_SUMMONER);
				player.setPlayerClass(ELEMENTAL_SUMMONER);
				player.setBaseClass(ELEMENTAL_SUMMONER);
				
				// SystemMessage and cast skill is done by setClassId.
				player.broadcastUserInfo();
				giveItems(player, SHADOW_ITEM_EXCHANGE_COUPON_C_GRADE, 15);
				htmltext = "30115-40.htm"; // fnAfterClassChange22
			}
			else
			{
				htmltext = "30115-41.htm"; // fnNoProof22
			}
		}
		
		return htmltext;
	}
	
	/**
	 * Handles the dialogue logic when a {@code Player} talks to an {@code Npc}.<br>
	 * It checks the player's class and category to determine which HTML file to display.
	 * @param npc The {@code Npc} entity that is being interacted with.
	 * @param player The {@code Player} entity who initiated the conversation.
	 * @return A {@code String} representing the name of the HTML file to be shown.
	 */
	@Override
	public String onTalk(Npc npc, Player player)
	{
		String htmltext = null;
		if (player.isInCategory(CategoryType.WIZARD_GROUP) && player.isInCategory(CategoryType.FOURTH_CLASS_GROUP) && (player.isInCategory(CategoryType.HUMAN_MALL_CLASS) || player.isInCategory(CategoryType.ELF_MALL_CLASS)))
		{
			htmltext = "30115-01.htm"; // fnYouAreFourthClass
		}
		else if (player.isInCategory(CategoryType.WIZARD_GROUP) && (player.isInCategory(CategoryType.HUMAN_MALL_CLASS) || player.isInCategory(CategoryType.ELF_MALL_CLASS)))
		{
			final PlayerClass playerClass = player.getPlayerClass();
			switch (playerClass)
			{
				case PlayerClass.WIZARD:
				case PlayerClass.SORCERER:
				case PlayerClass.NECROMANCER:
				case PlayerClass.WARLOCK:
				{
					htmltext = "30115-02.htm"; // fnClassList1
					break;
				}
				case PlayerClass.ELVEN_WIZARD:
				case PlayerClass.SPELLSINGER:
				case PlayerClass.ELEMENTAL_SUMMONER:
				{
					htmltext = "30115-12.htm"; // fnClassList2
					break;
				}
				default:
				{
					htmltext = "30115-19.htm"; // fnYouAreFirstClass
					break;
				}
			}
		}
		else
		{
			htmltext = "30115-20.htm"; // fnClassMismatch
		}
		
		return htmltext;
	}
	
	/**
	 * This is the entry point for the {@code ElfHumanWizardChange2} class.<br>
	 * It initializes a new instance of the script to start the program.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new ElfHumanWizardChange2();
	}
}
