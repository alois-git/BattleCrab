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
package quests.Q00372_LegacyOfInsolence;

import org.l2jmobius.commons.util.StringUtil;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.mechanics.script.QuestSound;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.script.State;

/**
 * Legacy Of Insolence (372)
 * @author Skache
 */
public class Q00372_LegacyOfInsolence extends Quest
{
	// NPCs
	private static final int WALDERAL = 30844;
	private static final int PATRIN = 30929;
	private static final int HOLLY = 30839;
	private static final int CLAUDIA = 31001;
	private static final int DESMOND = 30855;
	
	// Monsters
	private static final int HALLATES_INSPECTOR = 20825;
	private static final int PLATINUM_TRIBE_LORD = 20829;
	private static final int[][] MONSTERS_DROPS =
	{
		// @formatter:off
		{20817, 20821, 20825, 20829, 21069, 21063}, // npcId
		{5966, 5966, 5966, 5967, 5968, 5969}, // parchment (red, blue, black, white)
		{300000, 400000, 460000, 400000, 250000, 250000} // rate
		// @formatter:on
	};
	
	// Quest items
	private static final int FIRST_BLUEPRINT = 5989;
	private static final int LAST_BLUEPRINT = 6001;
	private static final int FIRST_IMPERIAL_GENEALOGY = 5984;
	private static final int LAST_IMPERIAL_GENEALOGY = 5988;
	private static final int FIRST_ANCIENT_EPIC = 5979;
	private static final int LAST_ANCIENT_EPIC = 5983;
	private static final int FIRST_REVELATION_OF_THE_SEALS = 5972;
	private static final int LAST_REVELATION_OF_THE_SEALS = 5978;
	
	// Dark Crystal rewards
	private static final int DARK_CRYSTAL_BOOTS_LINING = 5496;
	private static final int DARK_CRYSTAL_GLOVES_DESIGN = 5508;
	private static final int DARK_CRYSTAL_HELMET_DESIGN = 5525;
	private static final int DARK_CRYSTAL_BOOTS_RECIPE = 5368;
	private static final int DARK_CRYSTAL_GLOVES_RECIPE = 5392;
	private static final int DARK_CRYSTAL_HELMET_RECIPE = 5426;
	
	// Tallum rewards
	private static final int TALLUM_BOOTS_LINING = 5497;
	private static final int TALLUM_GLOVES_DESIGN = 5509;
	private static final int TALLUM_HELM_DESIGN = 5526;
	private static final int TALLUM_BOOTS_RECIPE = 5370;
	private static final int TALLUM_GLOVES_RECIPE = 5394;
	private static final int TALLUM_HELMET_RECIPE = 5428;
	
	// Nightmare rewards
	private static final int NIGHTMARE_BOOTS_LINING = 5502;
	private static final int NIGHTMARE_GAUNTLETS_DESIGN = 5514;
	private static final int NIGHTMARE_HELM_DESIGN = 5527;
	private static final int NIGHTMARE_BOOTS_RECIPE = 5380;
	private static final int NIGHTMARE_GAUNTLETS_RECIPE = 5404;
	private static final int NIGHTMARE_HELM_RECIPE = 5430;
	
	// Majestic rewards
	private static final int MAJESTIC_BOOTS_LINING = 5503;
	private static final int MAJESTIC_GAUNTLETS_DESIGN = 5515;
	private static final int MAJESTIC_CIRCLET_DESIGN = 5528;
	private static final int MAJESTIC_BOOTS_RECIPE = 5382;
	private static final int MAJESTIC_GAUNTLETS_RECIPE = 5406;
	private static final int MAJESTIC_CIRCLET_RECIPE = 5432;
	
	// Adena reward given by Holly, Patrin, Claudia and Desmond.
	private static final int ADENA_REWARD = 4000;
	
	public Q00372_LegacyOfInsolence()
	{
		super(372, "Legacy of Insolence");
		addStartNpc(WALDERAL);
		addTalkId(WALDERAL, PATRIN, HOLLY, CLAUDIA, DESMOND);
		addKillId(MONSTERS_DROPS[0]);
	}
	
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		String htmltext = event;
		final QuestState st = getQuestState(player, false);
		if (st == null)
		{
			return htmltext;
		}
		
		if (event.equals("30844-04.htm") && st.isCreated() && (player.getLevel() >= 59))
		{
			st.startQuest();
		}
		else if (event.equals("30844-05b.htm"))
		{
			if (st.isCond(1))
			{
				st.setCond(2, true);
			}
		}
		else if (event.equals("30844-07.htm"))
		{
			if (!hasBlueprints(player))
			{
				htmltext = "30844-06.htm";
			}
		}
		else if (StringUtil.isNumeric(event) && st.isStarted() && (Integer.parseInt(event) >= 0) && (Integer.parseInt(event) < 4))
		{
			if (!hasBlueprints(player))
			{
				htmltext = "30844-07a.htm";
			}
			else
			{
				takeQuestItems(player, FIRST_BLUEPRINT, LAST_BLUEPRINT);
				
				switch (Integer.parseInt(event))
				{
					case 0:
					{
						rewardDarkCrystal(player);
						break;
					}
					case 1:
					{
						rewardTallum(player);
						break;
					}
					case 2:
					{
						rewardNightmare(player);
						break;
					}
					case 3:
					{
						rewardMajestic(player);
						break;
					}
				}
				
				htmltext = "30844-07-" + event + ".htm";
			}
		}
		else if (event.equals("30844-09.htm") && st.isStarted())
		{
			st.exitQuest(true, true);
		}
		
		return htmltext;
	}
	
	@Override
	public String onTalk(Npc npc, Player player)
	{
		String htmltext = getNoQuestMsg(player);
		final QuestState st = getQuestState(player, true);
		
		switch (st.getState())
		{
			case State.CREATED:
			{
				htmltext = (player.getLevel() < 59) ? "30844-01.htm" : "30844-02.htm";
				break;
			}
			case State.STARTED:
			{
				switch (npc.getId())
				{
					case WALDERAL:
					{
						htmltext = "30844-05.htm";
						break;
					}
					case HOLLY:
					{
						if (!hasQuestItemSet(player, FIRST_IMPERIAL_GENEALOGY, LAST_IMPERIAL_GENEALOGY))
						{
							htmltext = "30839-01.htm";
						}
						else
						{
							takeQuestItems(player, FIRST_IMPERIAL_GENEALOGY, LAST_IMPERIAL_GENEALOGY);
							rewardHolly(player);
							htmltext = "30839-02.htm";
						}
						break;
					}
					case PATRIN:
					{
						if (!hasQuestItemSet(player, FIRST_ANCIENT_EPIC, LAST_ANCIENT_EPIC))
						{
							htmltext = "30929-01.htm";
						}
						else
						{
							takeQuestItems(player, FIRST_ANCIENT_EPIC, LAST_ANCIENT_EPIC);
							rewardPatrin(player);
							htmltext = "30929-02.htm";
						}
						break;
					}
					case CLAUDIA:
					{
						if (!hasQuestItemSet(player, FIRST_REVELATION_OF_THE_SEALS, LAST_REVELATION_OF_THE_SEALS))
						{
							htmltext = "31001-01.htm";
						}
						else
						{
							takeQuestItems(player, FIRST_REVELATION_OF_THE_SEALS, LAST_REVELATION_OF_THE_SEALS);
							rewardClaudia(player);
							htmltext = "31001-02.htm";
						}
						break;
					}
					case DESMOND:
					{
						if (!hasQuestItemSet(player, FIRST_REVELATION_OF_THE_SEALS, LAST_REVELATION_OF_THE_SEALS))
						{
							htmltext = "30855-01.htm";
						}
						else
						{
							takeQuestItems(player, FIRST_REVELATION_OF_THE_SEALS, LAST_REVELATION_OF_THE_SEALS);
							rewardDesmond(player);
							htmltext = "30855-02.htm";
						}
						break;
					}
				}
				break;
			}
		}
		
		return htmltext;
	}
	
	@Override
	public void onKill(Npc npc, Player player, boolean isPet)
	{
		// The inspector and the platinum tribe lord drop only for their killer, the others for a random party member.
		final int npcId = npc.getId();
		final QuestState st = ((npcId == HALLATES_INSPECTOR) || (npcId == PLATINUM_TRIBE_LORD)) ? getQuestState(player, false) : getRandomPartyMemberState(player, -1, 1, npc);
		if ((st == null) || !st.isStarted())
		{
			return;
		}
		
		for (int i = 0; i < MONSTERS_DROPS[0].length; i++)
		{
			if ((MONSTERS_DROPS[0][i] == npcId) && (getRandom(1000000) < MONSTERS_DROPS[2][i]))
			{
				final Player partyMember = st.getPlayer();
				giveItems(partyMember, MONSTERS_DROPS[1][i], 1);
				playSound(partyMember, QuestSound.ITEMSOUND_QUEST_ITEMGET);
				break;
			}
		}
	}
	
	/**
	 * Checks whether the player holds the 13 blueprints of the Tower of Insolence.
	 * @param player the player to check
	 * @return {@code true} if every blueprint is held, {@code false} otherwise
	 */
	private static boolean hasBlueprints(Player player)
	{
		return hasQuestItemSet(player, FIRST_BLUEPRINT, LAST_BLUEPRINT);
	}
	
	/**
	 * Checks whether the player holds at least one of every item of the given range.
	 * @param player the player to check
	 * @param firstItem the first item of the set
	 * @param lastItem the last item of the set
	 * @return {@code true} if every item is held, {@code false} otherwise
	 */
	private static boolean hasQuestItemSet(Player player, int firstItem, int lastItem)
	{
		for (int item = firstItem; item <= lastItem; item++)
		{
			if (!hasQuestItems(player, item))
			{
				return false;
			}
		}
		
		return true;
	}
	
	/**
	 * Takes one of every item of the given range.
	 * @param player the player to take the items from
	 * @param firstItem the first item of the set
	 * @param lastItem the last item of the set
	 */
	private static void takeQuestItems(Player player, int firstItem, int lastItem)
	{
		for (int item = firstItem; item <= lastItem; item++)
		{
			takeItems(player, item, 1);
		}
	}
	
	/**
	 * Rewards the Dark Crystal choice of Walderal.<br>
	 * Grants a single part, the three parts at once, a single recipe or the three recipes at once.
	 * @param player the player to reward
	 */
	private static void rewardDarkCrystal(Player player)
	{
		final int chance = getRandom(100);
		if (chance < 10)
		{
			rewardItems(player, DARK_CRYSTAL_BOOTS_LINING, 1);
		}
		else if (chance < 20)
		{
			rewardItems(player, DARK_CRYSTAL_GLOVES_DESIGN, 1);
		}
		else if (chance < 30)
		{
			rewardItems(player, DARK_CRYSTAL_HELMET_DESIGN, 1);
		}
		else if (chance < 40)
		{
			rewardItems(player, DARK_CRYSTAL_BOOTS_LINING, 1);
			rewardItems(player, DARK_CRYSTAL_GLOVES_DESIGN, 1);
			rewardItems(player, DARK_CRYSTAL_HELMET_DESIGN, 1);
		}
		else if (chance < 51)
		{
			rewardItems(player, DARK_CRYSTAL_BOOTS_RECIPE, 1);
		}
		else if (chance < 62)
		{
			rewardItems(player, DARK_CRYSTAL_GLOVES_RECIPE, 1);
		}
		else if (chance < 79)
		{
			rewardItems(player, DARK_CRYSTAL_HELMET_RECIPE, 1);
		}
		else
		{
			rewardItems(player, DARK_CRYSTAL_BOOTS_RECIPE, 1);
			rewardItems(player, DARK_CRYSTAL_GLOVES_RECIPE, 1);
			rewardItems(player, DARK_CRYSTAL_HELMET_RECIPE, 1);
		}
	}
	
	/**
	 * Rewards the Tallum choice of Walderal.<br>
	 * Grants a single part, the three parts at once, a single recipe or the three recipes at once.
	 * @param player the player to reward
	 */
	private static void rewardTallum(Player player)
	{
		final int chance = getRandom(100);
		if (chance < 10)
		{
			rewardItems(player, TALLUM_BOOTS_LINING, 1);
		}
		else if (chance < 20)
		{
			rewardItems(player, TALLUM_GLOVES_DESIGN, 1);
		}
		else if (chance < 30)
		{
			rewardItems(player, TALLUM_HELM_DESIGN, 1);
		}
		else if (chance < 40)
		{
			rewardItems(player, TALLUM_BOOTS_LINING, 1);
			rewardItems(player, TALLUM_GLOVES_DESIGN, 1);
			rewardItems(player, TALLUM_HELM_DESIGN, 1);
		}
		else if (chance < 51)
		{
			rewardItems(player, TALLUM_BOOTS_RECIPE, 1);
		}
		else if (chance < 62)
		{
			rewardItems(player, TALLUM_GLOVES_RECIPE, 1);
		}
		else if (chance < 79)
		{
			rewardItems(player, TALLUM_HELMET_RECIPE, 1);
		}
		else
		{
			rewardItems(player, TALLUM_BOOTS_RECIPE, 1);
			rewardItems(player, TALLUM_GLOVES_RECIPE, 1);
			rewardItems(player, TALLUM_HELMET_RECIPE, 1);
		}
	}
	
	/**
	 * Rewards the Nightmare choice of Walderal.<br>
	 * Grants a single part, the three parts at once, a single recipe or the three recipes at once.
	 * @param player the player to reward
	 */
	private static void rewardNightmare(Player player)
	{
		final int chance = getRandom(100);
		if (chance < 17)
		{
			rewardItems(player, NIGHTMARE_BOOTS_LINING, 1);
		}
		else if (chance < 34)
		{
			rewardItems(player, NIGHTMARE_GAUNTLETS_DESIGN, 1);
		}
		else if (chance < 49)
		{
			rewardItems(player, NIGHTMARE_HELM_DESIGN, 1);
		}
		else if (chance < 58)
		{
			rewardItems(player, NIGHTMARE_BOOTS_LINING, 1);
			rewardItems(player, NIGHTMARE_GAUNTLETS_DESIGN, 1);
			rewardItems(player, NIGHTMARE_HELM_DESIGN, 1);
		}
		else if (chance < 70)
		{
			rewardItems(player, NIGHTMARE_BOOTS_RECIPE, 1);
		}
		else if (chance < 82)
		{
			rewardItems(player, NIGHTMARE_GAUNTLETS_RECIPE, 1);
		}
		else if (chance < 92)
		{
			rewardItems(player, NIGHTMARE_HELM_RECIPE, 1);
		}
		else
		{
			rewardItems(player, NIGHTMARE_BOOTS_RECIPE, 1);
			rewardItems(player, NIGHTMARE_GAUNTLETS_RECIPE, 1);
			rewardItems(player, NIGHTMARE_HELM_RECIPE, 1);
		}
	}
	
	/**
	 * Rewards the Majestic choice of Walderal.<br>
	 * Grants a single part, the three parts at once, a single recipe or the three recipes at once.
	 * @param player the player to reward
	 */
	private static void rewardMajestic(Player player)
	{
		final int chance = getRandom(100);
		if (chance < 17)
		{
			rewardItems(player, MAJESTIC_BOOTS_LINING, 1);
		}
		else if (chance < 34)
		{
			rewardItems(player, MAJESTIC_GAUNTLETS_DESIGN, 1);
		}
		else if (chance < 49)
		{
			rewardItems(player, MAJESTIC_CIRCLET_DESIGN, 1);
		}
		else if (chance < 58)
		{
			rewardItems(player, MAJESTIC_BOOTS_LINING, 1);
			rewardItems(player, MAJESTIC_GAUNTLETS_DESIGN, 1);
			rewardItems(player, MAJESTIC_CIRCLET_DESIGN, 1);
		}
		else if (chance < 70)
		{
			rewardItems(player, MAJESTIC_BOOTS_RECIPE, 1);
		}
		else if (chance < 82)
		{
			rewardItems(player, MAJESTIC_GAUNTLETS_RECIPE, 1);
		}
		else if (chance < 92)
		{
			rewardItems(player, MAJESTIC_CIRCLET_RECIPE, 1);
		}
		else
		{
			rewardItems(player, MAJESTIC_BOOTS_RECIPE, 1);
			rewardItems(player, MAJESTIC_GAUNTLETS_RECIPE, 1);
			rewardItems(player, MAJESTIC_CIRCLET_RECIPE, 1);
		}
	}
	
	/**
	 * Rewards the Imperial Genealogy set handed to Holly.<br>
	 * Grants a single Dark Crystal part, the three parts at once or adena.
	 * @param player the player to reward
	 */
	private static void rewardHolly(Player player)
	{
		final int chance = getRandom(100);
		if (chance < 30)
		{
			rewardItems(player, DARK_CRYSTAL_BOOTS_LINING, 1);
		}
		else if (chance < 60)
		{
			rewardItems(player, DARK_CRYSTAL_GLOVES_DESIGN, 1);
		}
		else if (chance < 80)
		{
			rewardItems(player, DARK_CRYSTAL_HELMET_DESIGN, 1);
		}
		else if (chance < 90)
		{
			rewardItems(player, DARK_CRYSTAL_BOOTS_LINING, 1);
			rewardItems(player, DARK_CRYSTAL_GLOVES_DESIGN, 1);
			rewardItems(player, DARK_CRYSTAL_HELMET_DESIGN, 1);
		}
		else
		{
			giveAdena(player, ADENA_REWARD, true);
		}
	}
	
	/**
	 * Rewards the Ancient Epic set handed to Patrin.<br>
	 * Grants a single Tallum part, the three parts at once or adena.
	 * @param player the player to reward
	 */
	private static void rewardPatrin(Player player)
	{
		final int chance = getRandom(100);
		if (chance < 30)
		{
			rewardItems(player, TALLUM_BOOTS_LINING, 1);
		}
		else if (chance < 60)
		{
			rewardItems(player, TALLUM_GLOVES_DESIGN, 1);
		}
		else if (chance < 80)
		{
			rewardItems(player, TALLUM_HELM_DESIGN, 1);
		}
		else if (chance < 90)
		{
			rewardItems(player, TALLUM_BOOTS_LINING, 1);
			rewardItems(player, TALLUM_GLOVES_DESIGN, 1);
			rewardItems(player, TALLUM_HELM_DESIGN, 1);
		}
		else
		{
			giveAdena(player, ADENA_REWARD, true);
		}
	}
	
	/**
	 * Rewards the Revelation of the Seals set handed to Claudia.<br>
	 * Grants a single Nightmare part, the three parts at once or adena.
	 * @param player the player to reward
	 */
	private static void rewardClaudia(Player player)
	{
		final int chance = getRandom(100);
		if (chance < 31)
		{
			rewardItems(player, NIGHTMARE_BOOTS_LINING, 1);
		}
		else if (chance < 62)
		{
			rewardItems(player, NIGHTMARE_GAUNTLETS_DESIGN, 1);
		}
		else if (chance < 75)
		{
			rewardItems(player, NIGHTMARE_HELM_DESIGN, 1);
		}
		else if (chance < 83)
		{
			rewardItems(player, NIGHTMARE_BOOTS_LINING, 1);
			rewardItems(player, NIGHTMARE_GAUNTLETS_DESIGN, 1);
			rewardItems(player, NIGHTMARE_HELM_DESIGN, 1);
		}
		else
		{
			giveAdena(player, ADENA_REWARD, true);
		}
	}
	
	/**
	 * Rewards the Revelation of the Seals set handed to Desmond.<br>
	 * Grants a single Majestic part, the three parts at once or adena.
	 * @param player the player to reward
	 */
	private static void rewardDesmond(Player player)
	{
		final int chance = getRandom(100);
		if (chance < 31)
		{
			rewardItems(player, MAJESTIC_BOOTS_LINING, 1);
		}
		else if (chance < 62)
		{
			rewardItems(player, MAJESTIC_GAUNTLETS_DESIGN, 1);
		}
		else if (chance < 75)
		{
			rewardItems(player, MAJESTIC_CIRCLET_DESIGN, 1);
		}
		else if (chance < 83)
		{
			rewardItems(player, MAJESTIC_BOOTS_LINING, 1);
			rewardItems(player, MAJESTIC_GAUNTLETS_DESIGN, 1);
			rewardItems(player, MAJESTIC_CIRCLET_DESIGN, 1);
		}
		else
		{
			giveAdena(player, ADENA_REWARD, true);
		}
	}
}
