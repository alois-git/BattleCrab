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
package quests.Q00419_GetAPet;

import java.util.Arrays;
import java.util.HashMap;
import java.util.Map;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.mechanics.script.QuestSound;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.script.State;

/**
 * Get A Pet (419)
 * @author Skache
 */
public class Q00419_GetAPet extends Quest
{
	// NPCs
	private static final int MARTIN = 30731;
	private static final int BELLA = 30256;
	private static final int METTY = 30072;
	private static final int ELLIE = 30091;
	
	// Items
	private static final int ANIMAL_LOVER_LIST = 3417;
	private static final int ANIMAL_SLAYER_LIST_1 = 3418;
	private static final int ANIMAL_SLAYER_LIST_2 = 3419;
	private static final int ANIMAL_SLAYER_LIST_3 = 3420;
	private static final int ANIMAL_SLAYER_LIST_4 = 3421;
	private static final int ANIMAL_SLAYER_LIST_5 = 3422;
	private static final int BLOODY_FANG = 3423;
	private static final int BLOODY_CLAW = 3424;
	private static final int BLOODY_NAIL = 3425;
	private static final int BLOODY_KASHA_FANG = 3426;
	private static final int BLOODY_TARANTULA_NAIL = 3427;
	
	// Reward
	private static final int WOLF_COLLAR = 2375;
	
	// Misc
	private static final int MIN_LEVEL = 15;
	private static final int REQUIRED_PROOFS = 50;
	private static final int DROP_CHANCE_MAX = 1000000;
	private static final String QUIZ_QUESTIONS = "20 21 22 23 24 25 26 27 28 29 30 31 32 33";
	private static final int QUIZ_ANSWERS = 10;
	
	// Animal Lovers Association members, stored as flags of the progress variable.
	private static final int MET_BELLA = 1;
	private static final int MET_METTY = 2;
	private static final int MET_ELLIE = 4;
	private static final int MET_ALL_MEMBERS = MET_BELLA | MET_METTY | MET_ELLIE;
	
	// Droplist, mapped as npc id to proof, required list and chance.
	private static final Map<Integer, int[]> DROPLIST = new HashMap<>();
	static
	{
		// @formatter:off
		DROPLIST.put(20103, new int[]{BLOODY_FANG, ANIMAL_SLAYER_LIST_1, 600000});
		DROPLIST.put(20106, new int[]{BLOODY_FANG, ANIMAL_SLAYER_LIST_1, 750000});
		DROPLIST.put(20108, new int[]{BLOODY_FANG, ANIMAL_SLAYER_LIST_1, 1000000});
		DROPLIST.put(20460, new int[]{BLOODY_CLAW, ANIMAL_SLAYER_LIST_2, 600000});
		DROPLIST.put(20308, new int[]{BLOODY_CLAW, ANIMAL_SLAYER_LIST_2, 750000});
		DROPLIST.put(20466, new int[]{BLOODY_CLAW, ANIMAL_SLAYER_LIST_2, 1000000});
		DROPLIST.put(20025, new int[]{BLOODY_NAIL, ANIMAL_SLAYER_LIST_3, 600000});
		DROPLIST.put(20105, new int[]{BLOODY_NAIL, ANIMAL_SLAYER_LIST_3, 750000});
		DROPLIST.put(20034, new int[]{BLOODY_NAIL, ANIMAL_SLAYER_LIST_3, 1000000});
		DROPLIST.put(20474, new int[]{BLOODY_KASHA_FANG, ANIMAL_SLAYER_LIST_4, 600000});
		DROPLIST.put(20476, new int[]{BLOODY_KASHA_FANG, ANIMAL_SLAYER_LIST_4, 750000});
		DROPLIST.put(20478, new int[]{BLOODY_KASHA_FANG, ANIMAL_SLAYER_LIST_4, 1000000});
		DROPLIST.put(20403, new int[]{BLOODY_TARANTULA_NAIL, ANIMAL_SLAYER_LIST_5, 750000});
		DROPLIST.put(20508, new int[]{BLOODY_TARANTULA_NAIL, ANIMAL_SLAYER_LIST_5, 1000000});
		// @formatter:on
	}
	
	public Q00419_GetAPet()
	{
		super(419, "Get a Pet");
		registerQuestItems(ANIMAL_LOVER_LIST, ANIMAL_SLAYER_LIST_1, ANIMAL_SLAYER_LIST_2, ANIMAL_SLAYER_LIST_3, ANIMAL_SLAYER_LIST_4, ANIMAL_SLAYER_LIST_5, BLOODY_FANG, BLOODY_CLAW, BLOODY_NAIL, BLOODY_KASHA_FANG, BLOODY_TARANTULA_NAIL);
		addStartNpc(MARTIN);
		addTalkId(MARTIN, BELLA, ELLIE, METTY);
		addKillId(DROPLIST.keySet());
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
		
		switch (event)
		{
			case "task":
			{
				if (!st.isCreated() || (player.getLevel() < MIN_LEVEL))
				{
					return null;
				}
				
				final int slayerList;
				switch (player.getRace())
				{
					case HUMAN:
					{
						htmltext = "30731-04.htm";
						slayerList = ANIMAL_SLAYER_LIST_1;
						break;
					}
					case ELF:
					{
						htmltext = "30731-05.htm";
						slayerList = ANIMAL_SLAYER_LIST_2;
						break;
					}
					case DARK_ELF:
					{
						htmltext = "30731-06.htm";
						slayerList = ANIMAL_SLAYER_LIST_3;
						break;
					}
					case ORC:
					{
						htmltext = "30731-07.htm";
						slayerList = ANIMAL_SLAYER_LIST_4;
						break;
					}
					case DWARF:
					{
						htmltext = "30731-08.htm";
						slayerList = ANIMAL_SLAYER_LIST_5;
						break;
					}
					default:
					{
						return null;
					}
				}
				
				st.startQuest();
				giveItems(player, slayerList, 1);
				break;
			}
			case "30731-12.htm":
			{
				if (!st.isStarted())
				{
					return null;
				}
				
				playSound(player, QuestSound.ITEMSOUND_QUEST_MIDDLE);
				takeItems(player, ANIMAL_SLAYER_LIST_1, -1);
				takeItems(player, ANIMAL_SLAYER_LIST_2, -1);
				takeItems(player, ANIMAL_SLAYER_LIST_3, -1);
				takeItems(player, ANIMAL_SLAYER_LIST_4, -1);
				takeItems(player, ANIMAL_SLAYER_LIST_5, -1);
				takeItems(player, BLOODY_FANG, -1);
				takeItems(player, BLOODY_CLAW, -1);
				takeItems(player, BLOODY_NAIL, -1);
				takeItems(player, BLOODY_KASHA_FANG, -1);
				takeItems(player, BLOODY_TARANTULA_NAIL, -1);
				giveItems(player, ANIMAL_LOVER_LIST, 1);
				break;
			}
			case "test":
			{
				if (st.getInt("progress") != MET_ALL_MEMBERS)
				{
					return null;
				}
				
				st.unset("correct");
				st.set("quiz", QUIZ_QUESTIONS);
				return checkQuestions(st);
			}
			case "right":
			{
				if (st.get("quiz") == null)
				{
					return null;
				}
				
				st.set("correct", st.getInt("correct") + 1);
				return checkQuestions(st);
			}
			case "wrong":
			{
				if (st.get("quiz") == null)
				{
					return null;
				}
				
				st.unset("progress");
				st.unset("quiz");
				st.unset("correct");
				return "30731-14.htm";
			}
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
				if (npc.getId() != MARTIN)
				{
					break;
				}
				
				htmltext = (player.getLevel() < MIN_LEVEL) ? "30731-01.htm" : "30731-02.htm";
				break;
			}
			case State.STARTED:
			{
				switch (npc.getId())
				{
					case MARTIN:
					{
						if (hasAtLeastOneQuestItem(player, ANIMAL_SLAYER_LIST_1, ANIMAL_SLAYER_LIST_2, ANIMAL_SLAYER_LIST_3, ANIMAL_SLAYER_LIST_4, ANIMAL_SLAYER_LIST_5))
						{
							final int proofs = getQuestItemsCount(player, BLOODY_FANG) + getQuestItemsCount(player, BLOODY_CLAW) + getQuestItemsCount(player, BLOODY_NAIL) + getQuestItemsCount(player, BLOODY_KASHA_FANG) + getQuestItemsCount(player, BLOODY_TARANTULA_NAIL);
							if (proofs == 0)
							{
								htmltext = "30731-09.htm";
							}
							else if (proofs < REQUIRED_PROOFS)
							{
								htmltext = "30731-10.htm";
							}
							else
							{
								htmltext = "30731-11.htm";
							}
						}
						else if (st.getInt("progress") == MET_ALL_MEMBERS)
						{
							htmltext = "30731-13.htm";
						}
						else
						{
							htmltext = "30731-16.htm";
						}
						break;
					}
					case BELLA:
					{
						if (hasQuestItems(player, ANIMAL_LOVER_LIST))
						{
							meetMember(st, MET_BELLA);
							htmltext = "30256-01.htm";
						}
						break;
					}
					case METTY:
					{
						if (hasQuestItems(player, ANIMAL_LOVER_LIST))
						{
							meetMember(st, MET_METTY);
							htmltext = "30072-01.htm";
						}
						break;
					}
					case ELLIE:
					{
						if (hasQuestItems(player, ANIMAL_LOVER_LIST))
						{
							meetMember(st, MET_ELLIE);
							htmltext = "30091-01.htm";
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
		final QuestState st = getQuestState(player, false);
		if ((st == null) || !st.isStarted())
		{
			return;
		}
		
		final int[] drop = DROPLIST.get(npc.getId());
		final int proof = drop[0];
		if (!hasQuestItems(player, drop[1]) || (getQuestItemsCount(player, proof) >= REQUIRED_PROOFS) || (getRandom(DROP_CHANCE_MAX) >= drop[2]))
		{
			return;
		}
		
		giveItems(player, proof, 1);
		if (getQuestItemsCount(player, proof) < REQUIRED_PROOFS)
		{
			playSound(player, QuestSound.ITEMSOUND_QUEST_ITEMGET);
		}
		else
		{
			playSound(player, QuestSound.ITEMSOUND_QUEST_MIDDLE);
		}
	}
	
	/**
	 * Flags an Animal Lovers Association member as met, playing the middle quest sound once all of them are.
	 * @param st the quest state of the talking player
	 * @param member the member flag to store
	 */
	private static void meetMember(QuestState st, int member)
	{
		final int progress = st.getInt("progress");
		final int updated = progress | member;
		if (updated == progress)
		{
			return;
		}
		
		st.set("progress", updated);
		if (updated == MET_ALL_MEMBERS)
		{
			playSound(st.getPlayer(), QuestSound.ITEMSOUND_QUEST_MIDDLE);
		}
	}
	
	/**
	 * Serves the next examination question, or hands out the reward once enough of them are answered correctly.
	 * @param st the quest state of the examined player
	 * @return the question page, or the completion page
	 */
	private static String checkQuestions(QuestState st)
	{
		final int correct = st.getInt("correct");
		if (correct < QUIZ_ANSWERS)
		{
			final String[] questions = st.get("quiz").split(" ");
			final int index = getRandom(questions.length);
			final String question = questions[index];
			if (questions.length > (QUIZ_ANSWERS - correct))
			{
				questions[index] = questions[questions.length - 1];
				st.set("quiz", String.join(" ", Arrays.copyOf(questions, questions.length - 1)));
			}
			
			return "30731-" + question + ".htm";
		}
		
		final Player player = st.getPlayer();
		takeItems(player, ANIMAL_LOVER_LIST, -1);
		giveItems(player, WOLF_COLLAR, 1);
		st.exitQuest(true, true);
		
		return "30731-15.htm";
	}
}
