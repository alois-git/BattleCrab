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
package quests.Q00344_1000YearsTheEndOfLamentation;

import java.util.HashMap;
import java.util.Map;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.mechanics.script.QuestSound;
import org.l2jmobius.gameserver.mechanics.script.QuestState;

/**
 * 1000 years, the End of Lamentation (344)
 * @author Mobius
 */
public class Q00344_1000YearsTheEndOfLamentation extends Quest
{
	// NPCs
	private static final int GILMORE = 30754;
	private static final int RODEMAI = 30756;
	private static final int ORVEN = 30857;
	private static final int KAIEN = 30623;
	private static final int GARVARENTZ = 30704;
	
	// Items
	private static final int ARTICLE_DEAD_HERO = 4269;
	private static final int OLD_KEY = 4270;
	private static final int OLD_HILT = 4271;
	private static final int OLD_TOTEM = 4272;
	private static final int CRUCIFIX = 4273;
	
	// Drop chances
	private static final Map<Integer, Integer> CHANCES = new HashMap<>();
	static
	{
		CHANCES.put(20236, 38);
		CHANCES.put(20237, 49);
		CHANCES.put(20238, 46);
		CHANCES.put(20239, 49);
		CHANCES.put(20240, 53);
		CHANCES.put(20272, 38);
		CHANCES.put(20273, 49);
		CHANCES.put(20274, 46);
		CHANCES.put(20275, 49);
		CHANCES.put(20276, 53);
	}
	
	// Misc
	private static final int MIN_LEVEL = 48;
	
	public Q00344_1000YearsTheEndOfLamentation()
	{
		super(344, "1000 years, the End of Lamentation");
		registerQuestItems(ARTICLE_DEAD_HERO, OLD_KEY, OLD_HILT, OLD_TOTEM, CRUCIFIX);
		addStartNpc(GILMORE);
		addTalkId(GILMORE, RODEMAI, ORVEN, GARVARENTZ, KAIEN);
		addKillId(CHANCES.keySet());
	}
	
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		final QuestState st = getQuestState(player, false);
		if (st == null)
		{
			return null;
		}
		
		String htmltext = null;
		switch (event)
		{
			case "accept":
			{
				if (!st.isCreated() || (player.getLevel() < MIN_LEVEL))
				{
					break;
				}
				
				st.startQuest();
				st.setMemoState(0);
				htmltext = "30754-03.htm";
				break;
			}
			case "30754-04.htm":
			{
				if (!st.isStarted())
				{
					break;
				}
				
				st.setMemoState(1);
				htmltext = event;
				break;
			}
			case "exchange":
			{
				if (!st.isStarted())
				{
					break;
				}
				
				final int articles = getQuestItemsCount(player, ARTICLE_DEAD_HERO);
				if (articles < 1)
				{
					htmltext = "30754-06a.htm";
					break;
				}
				
				takeItems(player, ARTICLE_DEAD_HERO, -1);
				
				// The more articles brought at once, the better the chance one of them is a relic.
				if (getRandom(1000) >= articles)
				{
					giveAdena(player, articles * 60, true);
					htmltext = "30754-07.htm";
				}
				else
				{
					st.setMemoStateEx(1, articles);
					st.setMemoState(3);
					htmltext = "30754-08.htm";
				}
				break;
			}
			case "relic":
			{
				if (st.isStarted() && st.isMemoState(3))
				{
					htmltext = giveRelic(st);
				}
				break;
			}
			case "continue":
			{
				if (!st.isStarted())
				{
					break;
				}
				
				st.setMemoState(1);
				htmltext = "30754-15.htm";
				break;
			}
			case "quit":
			{
				if (!st.isStarted())
				{
					break;
				}
				
				st.exitQuest(true, true);
				htmltext = "30754-16.htm";
				break;
			}
			default:
			{
				break;
			}
		}
		
		return htmltext;
	}
	
	@Override
	public String onTalk(Npc npc, Player player)
	{
		String htmltext = getNoQuestMsg(player);
		final QuestState st = getQuestState(player, true);
		
		if (st.isCreated())
		{
			if (npc.getId() == GILMORE)
			{
				htmltext = (player.getLevel() < MIN_LEVEL) ? "30754-01.htm" : "30754-02.htm";
			}
		}
		else if (st.isStarted())
		{
			final int memoState = st.getMemoState();
			switch (npc.getId())
			{
				case GILMORE:
				{
					switch (memoState)
					{
						case 0:
						{
							st.setMemoState(1);
							htmltext = "30754-04.htm";
							break;
						}
						case 1:
						case 2:
						{
							htmltext = hasQuestItems(player, ARTICLE_DEAD_HERO) ? "30754-06.htm" : "30754-05.htm";
							break;
						}
						case 3:
						{
							htmltext = giveRelic(st);
							break;
						}
						case 4:
						{
							htmltext = "30754-13.htm";
							break;
						}
						case 5:
						case 6:
						case 7:
						case 8:
						{
							final int adena = st.getMemoStateEx(1) * 50;
							switch (memoState)
							{
								case 5:
								{
									giveAdena(player, adena + 1500, true);
									break;
								}
								case 6:
								{
									giveAdena(player, adena, true);
									giveItems(player, 4044, 1); // Thons
									break;
								}
								case 7:
								{
									giveAdena(player, adena, true);
									giveItems(player, 4043, 1); // Asofe
									break;
								}
								case 8:
								{
									giveAdena(player, adena, true);
									giveItems(player, 4042, 1); // Enria
									break;
								}
								default:
								{
									break;
								}
							}
							
							st.setMemoStateEx(1, 0);
							st.setMemoState(1);
							htmltext = "30754-14.htm";
							break;
						}
						default:
						{
							break;
						}
					}
					break;
				}
				case RODEMAI:
				{
					htmltext = deliverRelic(st, RODEMAI, OLD_KEY, 5);
					break;
				}
				case KAIEN:
				{
					htmltext = deliverRelic(st, KAIEN, OLD_HILT, 6);
					break;
				}
				case GARVARENTZ:
				{
					htmltext = deliverRelic(st, GARVARENTZ, OLD_TOTEM, 7);
					break;
				}
				case ORVEN:
				{
					htmltext = deliverRelic(st, ORVEN, CRUCIFIX, 8);
					break;
				}
				default:
				{
					break;
				}
			}
		}
		
		return htmltext;
	}
	
	private String giveRelic(QuestState st)
	{
		final Player player = st.getPlayer();
		final int chance = getRandom(100);
		final String htmltext;
		if (chance < 25)
		{
			giveItems(player, OLD_KEY, 1);
			htmltext = "30754-09.htm";
		}
		else if (chance < 50)
		{
			giveItems(player, OLD_HILT, 1);
			htmltext = "30754-10.htm";
		}
		else if (chance < 75)
		{
			giveItems(player, OLD_TOTEM, 1);
			htmltext = "30754-11.htm";
		}
		else
		{
			giveItems(player, CRUCIFIX, 1);
			htmltext = "30754-12.htm";
		}
		
		st.setMemoState(4);
		st.setCond(2, true);
		return htmltext;
	}
	
	private String deliverRelic(QuestState st, int npcId, int relic, int memoState)
	{
		final Player player = st.getPlayer();
		if (hasQuestItems(player, relic))
		{
			final int chance = getRandom(100);
			switch (relic)
			{
				case OLD_KEY:
				{
					if (chance < 40)
					{
						giveItems(player, 1879, 55); // Cokes
					}
					else if (chance < 90)
					{
						giveItems(player, 951, 1); // Scroll: Enchant Weapon (C-Grade)
					}
					else
					{
						giveItems(player, 885, 1); // Ring of Ages
					}
					break;
				}
				case OLD_HILT:
				{
					if (chance < 53)
					{
						giveItems(player, 1874, 25); // Oriharukon Ore
					}
					else if (chance < 77)
					{
						giveItems(player, 1887, 10); // Varnish of Purity
					}
					else if (chance < 99)
					{
						giveItems(player, 951, 1); // Scroll: Enchant Weapon (C-Grade)
					}
					else
					{
						giveItems(player, 133, 1); // Raid Sword
					}
					break;
				}
				case OLD_TOTEM:
				{
					if (chance < 48)
					{
						giveItems(player, 1882, 70); // Leather
					}
					else if (chance < 98)
					{
						giveItems(player, 1881, 50); // Coarse Bone Powder
					}
					else
					{
						giveItems(player, 191, 1); // Heavy Doom Hammer
					}
					break;
				}
				case CRUCIFIX:
				{
					if (chance < 50)
					{
						giveItems(player, 1875, 19); // Stone of Purity
					}
					else if (chance < 70)
					{
						giveItems(player, 952, 5); // Scroll: Enchant Armor (C-Grade)
					}
					else
					{
						giveItems(player, 2437, 1); // Drake Leather Boots
					}
					break;
				}
				default:
				{
					break;
				}
			}
			
			takeItems(player, relic, -1);
			st.setMemoState(memoState);
			return npcId + "-01.htm";
		}
		
		if (st.isMemoState(memoState))
		{
			return npcId + "-02.htm";
		}
		
		return getNoQuestMsg(player);
	}
	
	@Override
	public void onKill(Npc npc, Player player, boolean isPet)
	{
		final QuestState st = getQuestState(player, false);
		if ((st == null) || !st.isStarted())
		{
			return;
		}
		
		final int memoState = st.getMemoState();
		if ((memoState < 1) || (memoState > 2))
		{
			return;
		}
		
		if (getRandom(100) < CHANCES.get(npc.getId()))
		{
			giveItems(player, ARTICLE_DEAD_HERO, 1);
			playSound(player, QuestSound.ITEMSOUND_QUEST_ITEMGET);
			st.setMemoState(2);
		}
	}
}
