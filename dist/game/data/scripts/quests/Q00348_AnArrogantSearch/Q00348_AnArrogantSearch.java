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
package quests.Q00348_AnArrogantSearch;

import java.util.ArrayList;
import java.util.List;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.groups.Party;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.mechanics.script.QuestSound;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.util.ArrayUtil;

/**
 * An Arrogant Search (348)
 * @author Mobius
 */
public class Q00348_AnArrogantSearch extends Quest
{
	// NPCs
	private static final int HANELLIN = 30864;
	private static final int CLAUDIA_ATHEBALDT = 31001;
	private static final int MARTIEN = 30645;
	private static final int HARNE = 30144;
	private static final int ARK_GUARDIAN_CORPSE = 30980;
	private static final int HOLY_ARK_OF_SECRECY_1 = 30977;
	private static final int HOLY_ARK_OF_SECRECY_2 = 30978;
	private static final int HOLY_ARK_OF_SECRECY_3 = 30979;
	private static final int GUSTAV_ATHEBALDT = 30760;
	private static final int HARDIN = 30832;
	private static final int IASON_HEINE = 30969;
	
	// Monsters
	private static final int LESSER_GIANT_MAGE = 20657;
	private static final int PLATINUM_TRIBE_SHAMAN = 20828;
	private static final int PLATINUM_TRIBE_OVERLORD = 20829;
	private static final int[] ANGELS =
	{
		20831, // Seal Angel
		20859, // Guardian Angel
		20860, // Seal Angel
	};
	
	// Quest Monsters
	private static final int ANGEL_KILLER = 27184;
	private static final int ARK_GUARDIAN_ELBEROTH = 27182;
	private static final int ARK_GUARDIAN_SHADOW_FANG = 27183;
	
	// Items
	private static final int TITAN_POWERSTONE = 4287;
	private static final int HANELLIN_FIRST_LETTER = 4288;
	private static final int HANELLIN_SECOND_LETTER = 4289;
	private static final int HANELLIN_THIRD_LETTER = 4290;
	private static final int FIRST_KEY_OF_ARK = 4291;
	private static final int SECOND_KEY_OF_ARK = 4292;
	private static final int THIRD_KEY_OF_ARK = 4293;
	private static final int WHITE_FABRIC = 4294;
	private static final int BLOODED_FABRIC = 4295;
	private static final int BOOK_OF_SAINT = 4397;
	private static final int BLOOD_OF_SAINT = 4398;
	private static final int BOUGH_OF_SAINT = 4399;
	private static final int ANTIDOTE = 1831;
	private static final int HEALING_POTION = 1061;
	
	// Misc
	private static final int MIN_LEVEL = 60;
	private static final long GUARDIAN_DESPAWN_DELAY = 600000;
	private static final int[] DAGGER_CLASSES =
	{
		8,
		23,
		36,
		93,
		101,
		108,
	};
	private static final int[] SWORD_CLASSES =
	{
		5,
		6,
		17,
		20,
		21,
		33,
		34,
		43,
		90,
		91,
		98,
		99,
		100,
		106,
		107,
		112,
	};
	private static final int[] BOW_CLASSES =
	{
		9,
		24,
		37,
		92,
		102,
		109,
	};
	private static final int[] AXE_CLASSES =
	{
		2,
		16,
		30,
		88,
		97,
		105,
	};
	private static final int[] LANCE_CLASSES =
	{
		3,
		55,
		57,
		89,
		117,
		118,
	};
	private static final int[] STAFF_CLASSES =
	{
		12,
		27,
		51,
		94,
		103,
		115,
	};
	private static final int[] KNIFE_CLASSES =
	{
		13,
		40,
		95,
		110,
	};
	private static final int[] SUMMONER_CLASSES =
	{
		28,
		41,
		104,
		111,
	};
	
	// NPCs instances, in order to avoid infinite instances creation speaking to chests.
	private Npc _elberoth;
	private Npc _shadowFang;
	private Npc _angelKiller;
	
	public Q00348_AnArrogantSearch()
	{
		super(348, "An Arrogant Search");
		registerQuestItems(TITAN_POWERSTONE, HANELLIN_FIRST_LETTER, HANELLIN_SECOND_LETTER, HANELLIN_THIRD_LETTER, FIRST_KEY_OF_ARK, SECOND_KEY_OF_ARK, THIRD_KEY_OF_ARK, WHITE_FABRIC, BOOK_OF_SAINT, BLOOD_OF_SAINT, BOUGH_OF_SAINT);
		addStartNpc(HANELLIN);
		addTalkId(HANELLIN, CLAUDIA_ATHEBALDT, MARTIEN, HARNE, HOLY_ARK_OF_SECRECY_1, HOLY_ARK_OF_SECRECY_2, HOLY_ARK_OF_SECRECY_3, ARK_GUARDIAN_CORPSE, GUSTAV_ATHEBALDT, HARDIN, IASON_HEINE);
		addSpawnId(ARK_GUARDIAN_ELBEROTH, ARK_GUARDIAN_SHADOW_FANG, ANGEL_KILLER);
		addAttackId(ARK_GUARDIAN_ELBEROTH, ARK_GUARDIAN_SHADOW_FANG, ANGEL_KILLER, PLATINUM_TRIBE_SHAMAN, PLATINUM_TRIBE_OVERLORD);
		addKillId(LESSER_GIANT_MAGE, ARK_GUARDIAN_ELBEROTH, ARK_GUARDIAN_SHADOW_FANG, PLATINUM_TRIBE_SHAMAN, PLATINUM_TRIBE_OVERLORD);
		addKillId(ANGELS);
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
			case "30864-03.htm":
			case "30864-04.htm":
			{
				if (st.isCreated() && (player.getLevel() >= MIN_LEVEL))
				{
					htmltext = event;
				}
				break;
			}
			case "30864-05.htm":
			{
				if (st.isCreated() && (player.getLevel() >= MIN_LEVEL))
				{
					st.startQuest();
					st.setCond(2);
					st.setMemoState(1);
					htmltext = event;
				}
				break;
			}
			case "30864-09.htm":
			{
				if (st.isStarted() && (st.isMemoState(2) || (st.isMemoState(1) && hasQuestItems(player, TITAN_POWERSTONE))))
				{
					st.setMemoState(4);
					st.setMemoStateEx(1, 0);
					st.setCond(4, true);
					htmltext = event;
				}
				break;
			}
			case "30864-17.htm":
			{
				if (st.isStarted() && st.isMemoState(4) && st.isMemoStateEx(1, 0))
				{
					htmltext = giveLetters(st);
				}
				break;
			}
			case "30864-21.htm":
			case "30864-22.htm":
			case "30864-23.htm":
			case "30864-32.htm":
			case "30144-02.htm":
			case "30645-02.htm":
			case "31001-02.htm":
			{
				if (st.isStarted())
				{
					htmltext = event;
				}
				break;
			}
			case "30864-33.htm":
			{
				if (st.isStarted() && st.isMemoState(10) && hasQuestItems(player, WHITE_FABRIC))
				{
					st.setMemoState(11);
					htmltext = event;
				}
				break;
			}
			case "30864-35.htm":
			{
				if (st.isStarted() && st.isMemoState(11))
				{
					htmltext = event;
				}
				break;
			}
			case "30864-36.htm":
			case "30864-37.htm":
			{
				if (st.isStarted() && st.isMemoState(11) && st.isMemoStateEx(1, 0) && hasQuestItems(player, WHITE_FABRIC))
				{
					if (event.equals("30864-36.htm"))
					{
						// Walks away with a single blooded fabric for the Emperor.
						giveAdena(player, 49000, true);
						st.setMemoState(12);
						st.setCond(24, true);
					}
					else
					{
						st.setMemoState(13);
						st.setCond(25, true);
					}
					
					st.setMemoStateEx(1, 20000);
					htmltext = event;
				}
				break;
			}
			case "30864-50.htm":
			{
				if (st.isStarted() && st.isMemoState(15))
				{
					st.setMemoState(16);
					htmltext = event;
				}
				break;
			}
			case "30864-51.htm":
			{
				if (st.isStarted() && (st.isMemoState(15) || st.isMemoState(16)))
				{
					htmltext = giveAngelFabric(st);
				}
				break;
			}
			case "30864-56.htm":
			{
				if (st.isStarted() && st.isMemoState(19))
				{
					giveItems(player, WHITE_FABRIC, 10);
					st.setMemoState(17);
					st.setMemoStateEx(1, 0);
					st.setCond(29, true);
					htmltext = event;
				}
				break;
			}
			case "30864-57.htm":
			{
				if (st.isStarted())
				{
					st.exitQuest(true, true);
					htmltext = event;
				}
				break;
			}
			case "30864-58.htm":
			{
				if (st.isStarted() && st.isMemoState(17) && (getQuestItemsCount(player, BLOODED_FABRIC) >= 10))
				{
					st.setMemoState(18);
					st.setCond(27, true);
					htmltext = event;
				}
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
		final QuestState st = getQuestState(player, true);
		if (st.isCompleted())
		{
			return getNoQuestMsg(player);
		}
		
		final int npcId = npc.getId();
		if (st.isCreated())
		{
			if (npcId == HANELLIN)
			{
				return (player.getLevel() < MIN_LEVEL) ? "30864-01.htm" : "30864-02.htm";
			}
			
			return getNoQuestMsg(player);
		}
		
		String htmltext = null;
		final int memoState = st.getMemoState();
		final int memoStateEx = st.getMemoStateEx(1);
		switch (npcId)
		{
			case HANELLIN:
			{
				htmltext = talkHanellin(st, memoState, memoStateEx);
				break;
			}
			case HARNE:
			{
				if (hasQuestItems(player, HANELLIN_FIRST_LETTER))
				{
					takeItems(player, HANELLIN_FIRST_LETTER, -1);
					st.setMemoStateEx(1, memoStateEx + 10);
					addRadar(player, -2908, 44128, -2712);
					htmltext = "30144-01.htm";
				}
				else if ((memoState < 8) && (((memoStateEx % 100) / 10) == 1) && !hasQuestItems(player, FIRST_KEY_OF_ARK))
				{
					addRadar(player, -2908, 44128, -2712);
					htmltext = "30144-03.htm";
				}
				else if (hasQuestItems(player, FIRST_KEY_OF_ARK))
				{
					addRadar(player, -2908, 44128, -2712);
					htmltext = "30144-04.htm";
				}
				else if (hasQuestItems(player, BLOOD_OF_SAINT))
				{
					htmltext = "30144-05.htm";
				}
				break;
			}
			case ARK_GUARDIAN_CORPSE:
			{
				if (hasAtLeastOneQuestItem(player, FIRST_KEY_OF_ARK, BLOOD_OF_SAINT))
				{
					htmltext = "30980-03.htm";
				}
				else if (memoState < 8)
				{
					final int progress = (memoStateEx % 100) / 10;
					if (progress == 1)
					{
						if ((_angelKiller == null) || !_angelKiller.isSpawned())
						{
							_angelKiller = addSpawn(ANGEL_KILLER, npc, false, GUARDIAN_DESPAWN_DELAY);
						}
						
						htmltext = "30980-01.htm";
					}
					else if (progress == 2)
					{
						giveItems(player, FIRST_KEY_OF_ARK, 1);
						addRadar(player, -418, 44174, -3568);
						htmltext = "30980-02.htm";
					}
				}
				break;
			}
			case HOLY_ARK_OF_SECRECY_1:
			{
				if (hasQuestItems(player, FIRST_KEY_OF_ARK))
				{
					htmltext = openArk(st, FIRST_KEY_OF_ARK, BLOOD_OF_SAINT, 20, "30977-02.htm");
				}
				else if ((memoState <= 8) && (((memoStateEx % 100) / 10) == 0) && hasQuestItems(player, BLOOD_OF_SAINT))
				{
					htmltext = "30977-03.htm";
				}
				else if ((memoState < 8) && (((memoStateEx % 100) / 10) == 1) && !hasQuestItems(player, BLOOD_OF_SAINT))
				{
					htmltext = "30977-04.htm";
				}
				break;
			}
			case CLAUDIA_ATHEBALDT:
			{
				if (hasQuestItems(player, HANELLIN_SECOND_LETTER))
				{
					takeItems(player, HANELLIN_SECOND_LETTER, -1);
					st.setMemoStateEx(1, memoStateEx + 100);
					addRadar(player, 181472, 7158, -2725);
					htmltext = "31001-01.htm";
				}
				else if ((memoState < 8) && (((memoStateEx % 1000) / 100) == 1) && !hasQuestItems(player, SECOND_KEY_OF_ARK))
				{
					addRadar(player, 181472, 7158, -2725);
					htmltext = "31001-03.htm";
				}
				else if (hasQuestItems(player, SECOND_KEY_OF_ARK))
				{
					addRadar(player, 181472, 7158, -2725);
					htmltext = "31001-04.htm";
				}
				else if (hasQuestItems(player, BOOK_OF_SAINT))
				{
					htmltext = "31001-05.htm";
				}
				break;
			}
			case HOLY_ARK_OF_SECRECY_2:
			{
				if ((memoState < 8) && (((memoStateEx % 1000) / 100) == 1) && !hasQuestItems(player, SECOND_KEY_OF_ARK))
				{
					if ((_elberoth == null) || !_elberoth.isSpawned())
					{
						_elberoth = addSpawn(ARK_GUARDIAN_ELBEROTH, npc, false, GUARDIAN_DESPAWN_DELAY);
					}
					
					htmltext = "30978-01.htm";
				}
				else if (hasQuestItems(player, SECOND_KEY_OF_ARK))
				{
					htmltext = openArk(st, SECOND_KEY_OF_ARK, BOOK_OF_SAINT, 200, "30978-02.htm");
				}
				else if ((memoState <= 8) && (((memoStateEx % 1000) / 100) == 0) && hasQuestItems(player, BOOK_OF_SAINT))
				{
					htmltext = "30978-03.htm";
				}
				break;
			}
			case MARTIEN:
			{
				if (hasQuestItems(player, HANELLIN_THIRD_LETTER))
				{
					takeItems(player, HANELLIN_THIRD_LETTER, -1);
					st.setMemoStateEx(1, memoStateEx + 1000);
					addRadar(player, 50693, 158674, 376);
					htmltext = "30645-01.htm";
				}
				else if ((memoState < 8) && (((memoStateEx % 10000) / 1000) == 1) && !hasQuestItems(player, THIRD_KEY_OF_ARK))
				{
					addRadar(player, 50693, 158674, 376);
					htmltext = "30645-03.htm";
				}
				else if (hasQuestItems(player, THIRD_KEY_OF_ARK))
				{
					addRadar(player, 50693, 158674, 376);
					htmltext = "30645-04.htm";
				}
				else if (hasQuestItems(player, BOUGH_OF_SAINT))
				{
					htmltext = "30645-05.htm";
				}
				break;
			}
			case HOLY_ARK_OF_SECRECY_3:
			{
				if ((memoState < 8) && (((memoStateEx % 10000) / 1000) == 1) && !hasQuestItems(player, THIRD_KEY_OF_ARK))
				{
					if ((_shadowFang == null) || !_shadowFang.isSpawned())
					{
						_shadowFang = addSpawn(ARK_GUARDIAN_SHADOW_FANG, npc, false, GUARDIAN_DESPAWN_DELAY);
					}
					
					htmltext = "30979-01.htm";
				}
				else if (hasQuestItems(player, THIRD_KEY_OF_ARK))
				{
					htmltext = openArk(st, THIRD_KEY_OF_ARK, BOUGH_OF_SAINT, 2000, "30979-02.htm");
				}
				else if ((memoState <= 8) && (((memoStateEx % 10000) / 1000) == 0) && hasQuestItems(player, BOUGH_OF_SAINT))
				{
					htmltext = "30979-03.htm";
				}
				break;
			}
			case GUSTAV_ATHEBALDT:
			{
				if (memoState == 18)
				{
					htmltext = deliverBloodedFabric(st, 1, 3, "30760");
				}
				break;
			}
			case HARDIN:
			{
				if (memoState == 18)
				{
					htmltext = deliverBloodedFabric(st, 2, 1, "30832");
				}
				break;
			}
			case IASON_HEINE:
			{
				if (memoState == 18)
				{
					htmltext = deliverBloodedFabric(st, 4, 6, "30969");
				}
				break;
			}
			default:
			{
				break;
			}
		}
		
		return (htmltext == null) ? getNoQuestMsg(player) : htmltext;
	}
	
	private String talkHanellin(QuestState st, int memoState, int memoStateEx)
	{
		final Player player = st.getPlayer();
		switch (memoState)
		{
			case 1:
			{
				if (!hasQuestItems(player, TITAN_POWERSTONE))
				{
					return "30864-06.htm";
				}
				
				takeItems(player, TITAN_POWERSTONE, 1);
				st.setMemoState(2);
				return "30864-07.htm";
			}
			case 2:
			{
				return "30864-07.htm";
			}
			case 4:
			{
				return (memoStateEx == 0) ? giveLetters(st) : null;
			}
			case 5:
			{
				return ((memoStateEx % 10) == 0) ? "30864-24.htm" : null;
			}
			case 6:
			case 7:
			{
				return "30864-28.htm";
			}
			case 8:
			{
				if (!hasQuestItems(player, BOOK_OF_SAINT, BLOOD_OF_SAINT, BOUGH_OF_SAINT))
				{
					return "30864-29t.htm";
				}
				
				takeItems(player, BOOK_OF_SAINT, 1);
				takeItems(player, BLOOD_OF_SAINT, 1);
				takeItems(player, BOUGH_OF_SAINT, 1);
				st.setMemoState(9);
				st.setCond(22, true);
				return "30864-29.htm";
			}
			case 9:
			{
				if ((getQuestItemsCount(player, ANTIDOTE) < 5) || !hasQuestItems(player, HEALING_POTION))
				{
					return "30864-30.htm";
				}
				
				takeItems(player, ANTIDOTE, 5);
				takeItems(player, HEALING_POTION, 1);
				giveItems(player, WHITE_FABRIC, 1);
				st.setMemoState(10);
				return "30864-31.htm";
			}
			case 10:
			{
				return hasQuestItems(player, WHITE_FABRIC) ? "30864-32.htm" : null;
			}
			case 11:
			{
				return hasQuestItems(player, WHITE_FABRIC) ? "30864-35.htm" : null;
			}
			case 12:
			{
				return hasQuestItems(player, WHITE_FABRIC) ? "30864-38.htm" : null;
			}
			case 13:
			{
				return hasQuestItems(player, WHITE_FABRIC) ? "30864-39.htm" : null;
			}
			case 14:
			{
				giveClassReward(player);
				st.setMemoState(15);
				return "30864-49.htm";
			}
			case 15:
			{
				return "30864-50.htm";
			}
			case 16:
			{
				return giveAngelFabric(st);
			}
			case 17:
			{
				final int bloodedFabrics = getQuestItemsCount(player, BLOODED_FABRIC);
				if (bloodedFabrics >= 10)
				{
					return "30864-53.htm";
				}
				
				if (hasQuestItems(player, WHITE_FABRIC))
				{
					return "30864-52.htm";
				}
				
				takeItems(player, BLOODED_FABRIC, -1);
				giveAdena(player, (bloodedFabrics * 1000) + 4000, true);
				st.exitQuest(true, true);
				return "30864-54.htm";
			}
			case 18:
			{
				return finishDeliveries(st, memoStateEx % 10);
			}
			case 19:
			{
				return "30864-55.htm";
			}
			default:
			{
				return null;
			}
		}
	}
	
	private String giveLetters(QuestState st)
	{
		final Player player = st.getPlayer();
		giveItems(player, HANELLIN_FIRST_LETTER, 1);
		giveItems(player, HANELLIN_SECOND_LETTER, 1);
		giveItems(player, HANELLIN_THIRD_LETTER, 1);
		st.setMemoState(5);
		st.setCond(5, true);
		return "30864-17.htm";
	}
	
	private String openArk(QuestState st, int key, int relic, int progress, String htmltext)
	{
		final Player player = st.getPlayer();
		takeItems(player, key, -1);
		giveItems(player, relic, 1);
		st.setMemoStateEx(1, st.getMemoStateEx(1) - progress);
		st.setMemoState(st.getMemoState() + 1);
		if (hasQuestItems(player, BOOK_OF_SAINT, BLOOD_OF_SAINT, BOUGH_OF_SAINT))
		{
			st.setCond(21, true);
		}
		else
		{
			playSound(player, QuestSound.ITEMSOUND_QUEST_ITEMGET);
		}
		
		return htmltext;
	}
	
	private String giveAngelFabric(QuestState st)
	{
		final Player player = st.getPlayer();
		giveItems(player, WHITE_FABRIC, hasQuestItems(player, BLOODED_FABRIC) ? 9 : 10);
		st.setMemoState(17);
		st.setMemoStateEx(1, 0);
		st.setCond(26, true);
		return "30864-51.htm";
	}
	
	private String deliverBloodedFabric(QuestState st, int flag, int count, String npcId)
	{
		final int memoStateEx = st.getMemoStateEx(1);
		if (((memoStateEx % (flag * 2)) / flag) == 1)
		{
			return npcId + "-02.htm";
		}
		
		final Player player = st.getPlayer();
		if (getQuestItemsCount(player, BLOODED_FABRIC) < count)
		{
			return npcId + "-03.htm";
		}
		
		takeItems(player, BLOODED_FABRIC, count);
		st.setMemoStateEx(1, memoStateEx + flag);
		return npcId + "-01.htm";
	}
	
	private String finishDeliveries(QuestState st, int deliveries)
	{
		final Player player = st.getPlayer();
		if (deliveries == 7)
		{
			giveClassReward(player);
			st.setMemoState(19);
			st.setCond(28, true);
			return "30864-60.htm";
		}
		
		// Gustav wants 3 fabrics, Hardin 1 and Iason 6.
		int spent = 0;
		int delivered = 0;
		if ((deliveries & 4) != 0)
		{
			spent += 6;
			delivered++;
		}
		
		if ((deliveries & 2) != 0)
		{
			spent += 1;
			delivered++;
		}
		
		if ((deliveries & 1) != 0)
		{
			spent += 3;
			delivered++;
		}
		
		if ((getQuestItemsCount(player, BLOODED_FABRIC) + spent) >= 10)
		{
			return "30864-59.htm";
		}
		
		if (delivered > 0)
		{
			giveAdena(player, delivered * 12000, true);
		}
		
		st.exitQuest(true, true);
		return "30864-61.htm";
	}
	
	private void giveClassReward(Player player)
	{
		final int classId = player.getPlayerClass().getId();
		final boolean highLevel = player.getLevel() >= 69;
		if (ArrayUtil.contains(DAGGER_CLASSES, classId))
		{
			giveItems(player, highLevel ? 4119 : 4109, 1); // Demon Dagger Edge : Kris Edge
			giveItems(player, highLevel ? 1879 : 1888, 2); // Cokes : Synthetic Cokes
		}
		else if ((classId == 48) || (classId == 114))
		{
			if (highLevel)
			{
				giveItems(player, 4120, 1); // Bellion Cestus Edge
				giveItems(player, 1874, 2); // Oriharukon Ore
			}
			else
			{
				giveItems(player, 4111, 1); // Arthro Nail Blade
				giveItems(player, 1888, 2); // Synthetic Cokes
				giveItems(player, 1879, 1); // Cokes
			}
		}
		else if (ArrayUtil.contains(SWORD_CLASSES, classId))
		{
			giveItems(player, highLevel ? 4114 : 4107, 1); // Sword of Damascus Blade : Keshanberk Blade
			giveItems(player, highLevel ? 1874 : 1888, 2); // Oriharukon Ore : Synthetic Cokes
		}
		else if (ArrayUtil.contains(BOW_CLASSES, classId))
		{
			if (highLevel)
			{
				giveItems(player, 4121, 1); // Bow of Peril Shaft
				giveItems(player, 1881, 9); // Coarse Bone Powder
			}
			else
			{
				giveItems(player, 4112, 1); // Dark Elven Longbow Shaft
				giveItems(player, 1888, 2); // Synthetic Cokes
			}
		}
		else if (ArrayUtil.contains(AXE_CLASSES, classId))
		{
			if (highLevel)
			{
				giveItems(player, 4117, 1); // Art of Battle Axe Blade
				giveItems(player, 1874, 2); // Oriharukon Ore
			}
			else
			{
				giveItems(player, 4105, 1); // Heavy War Axe Head
				giveItems(player, 1888, 2); // Synthetic Cokes
				giveItems(player, 1879, 1); // Cokes
			}
		}
		else if (ArrayUtil.contains(LANCE_CLASSES, classId))
		{
			if (player.getLevel() >= 63)
			{
				giveItems(player, 4115, 1); // Lance Blade
				giveItems(player, 1874, 2); // Oriharukon Ore
			}
			else
			{
				giveItems(player, 4113, 1); // Great Axe Head
				giveItems(player, 4042, 1); // Enria
				giveItems(player, 1879, 1); // Cokes
			}
		}
		else if (ArrayUtil.contains(STAFF_CLASSES, classId))
		{
			if (player.getLevel() >= 63)
			{
				giveItems(player, 4118, 1); // Evil Spirit Head
				giveItems(player, 1872, 5); // Animal Bone
			}
			else
			{
				giveItems(player, 4106, 1); // Sprite's Staff Head
				giveItems(player, 1874, 4); // Oriharukon Ore
				giveItems(player, 1881, 1); // Coarse Bone Powder
			}
		}
		else if (ArrayUtil.contains(KNIFE_CLASSES, classId))
		{
			giveItems(player, 4110, 1); // Hell Knife Edge
			giveItems(player, 1888, 2); // Synthetic Cokes
			giveItems(player, 1872, 2); // Animal Bone
		}
		else if ((classId == 46) || (classId == 113))
		{
			giveItems(player, 4104, 1); // Great Sword Blade
			giveItems(player, 1887, 2); // Varnish of Purity
			giveItems(player, 1888, 2); // Synthetic Cokes
		}
		else if (ArrayUtil.contains(SUMMONER_CLASSES, classId))
		{
			giveItems(player, 4114, 1); // Sword of Damascus Blade
			giveItems(player, 4042, 1); // Enria
		}
		else if ((classId == 52) || (classId == 116))
		{
			giveItems(player, 4108, 1); // Sword of Valhalla Blade
			giveItems(player, 1874, 1); // Oriharukon Ore
			giveItems(player, 1887, 1); // Varnish of Purity
		}
		else if ((classId == 14) || (classId == 96))
		{
			giveItems(player, 4117, 1); // Art of Battle Axe Blade
			giveItems(player, 4042, 1); // Enria
		}
		else
		{
			giveAdena(player, 49000, true);
		}
	}
	
	@Override
	public void onSpawn(Npc npc)
	{
		switch (npc.getId())
		{
			case ARK_GUARDIAN_ELBEROTH:
			{
				npc.broadcastSay(ChatType.GENERAL, "This does not belong to you. Take your hands out!");
				break;
			}
			case ARK_GUARDIAN_SHADOW_FANG:
			{
				npc.broadcastSay(ChatType.GENERAL, "I don't believe it! Grrr!");
				break;
			}
			case ANGEL_KILLER:
			{
				npc.broadcastSay(ChatType.GENERAL, "I have the key, do you wish to steal it?");
				break;
			}
			default:
			{
				break;
			}
		}
	}
	
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isPet)
	{
		switch (npc.getId())
		{
			case ARK_GUARDIAN_ELBEROTH:
			{
				if (npc.isScriptValue(0))
				{
					npc.broadcastSay(ChatType.GENERAL, "...I feel very sorry, but I have taken your life.");
					npc.setScriptValue(1);
				}
				break;
			}
			case ARK_GUARDIAN_SHADOW_FANG:
			{
				if (npc.isScriptValue(0))
				{
					npc.broadcastSay(ChatType.GENERAL, "I will cover this mountain with your blood!");
					npc.setScriptValue(1);
				}
				break;
			}
			case ANGEL_KILLER:
			{
				final QuestState st = getQuestState(attacker, false);
				if ((st == null) || !st.isStarted())
				{
					break;
				}
				
				if (hasAtLeastOneQuestItem(attacker, FIRST_KEY_OF_ARK, BLOOD_OF_SAINT) || (st.getMemoState() >= 8))
				{
					npc.broadcastSay(ChatType.GENERAL, "Can't get rid of you... Did you get the key from the corpse?");
					break;
				}
				
				final int memoStateEx = st.getMemoStateEx(1);
				final int progress = (memoStateEx % 100) / 10;
				if (progress == 2)
				{
					npc.broadcastSay(ChatType.GENERAL, "Can't get rid of you... Did you get the key from the corpse?");
				}
				else if ((progress == 1) && (npc.getCurrentHp() < (npc.getMaxHp() * 0.3)))
				{
					st.setMemoStateEx(1, memoStateEx + 10);
					addRadar(attacker, -2908, 44128, -2712);
					npc.broadcastSay(ChatType.GENERAL, "Haha.. Really amusing! As for the key, search the corpse!");
					npc.deleteMe();
					_angelKiller = null;
				}
				break;
			}
			case PLATINUM_TRIBE_SHAMAN:
			case PLATINUM_TRIBE_OVERLORD:
			{
				soakWhiteFabric(attacker, npc, (npc.getId() == PLATINUM_TRIBE_SHAMAN) ? 60 : 70);
				break;
			}
			default:
			{
				break;
			}
		}
	}
	
	@Override
	public void onKill(Npc npc, Player player, boolean isPet)
	{
		switch (npc.getId())
		{
			case LESSER_GIANT_MAGE:
			{
				final QuestState st = getQuestState(player, false);
				if ((st != null) && st.isStarted() && st.isMemoState(1) && !hasQuestItems(player, TITAN_POWERSTONE) && (getRandom(100) < 64))
				{
					giveItems(player, TITAN_POWERSTONE, 1);
					playSound(player, QuestSound.ITEMSOUND_QUEST_ITEMGET);
				}
				break;
			}
			case ARK_GUARDIAN_ELBEROTH:
			{
				_elberoth = null;
				dropArkKey(player, npc, 1000, 100, SECOND_KEY_OF_ARK, BOOK_OF_SAINT, "Oh, dull-witted.. God, they...");
				break;
			}
			case ARK_GUARDIAN_SHADOW_FANG:
			{
				_shadowFang = null;
				dropArkKey(player, npc, 10000, 1000, THIRD_KEY_OF_ARK, BOUGH_OF_SAINT, "You do not know.. Seven seals are.. coughs");
				break;
			}
			case PLATINUM_TRIBE_SHAMAN:
			case PLATINUM_TRIBE_OVERLORD:
			{
				soakWhiteFabric(player, npc, (npc.getId() == PLATINUM_TRIBE_SHAMAN) ? 600 : 700);
				break;
			}
			default:
			{
				final Player member = getRandomFabricHolder(player, npc, 17, 17);
				if (member == null)
				{
					break;
				}
				
				final QuestState st = getQuestState(member, false);
				final int value = st.getMemoStateEx(1) + getRandom(100) + 100;
				st.setMemoStateEx(1, value);
				if ((st.getMemoStateEx(1) + value) > 750)
				{
					takeItems(member, WHITE_FABRIC, 1);
					giveItems(member, BLOODED_FABRIC, 1);
					playSound(member, QuestSound.ITEMSOUND_QUEST_MIDDLE);
					st.setMemoStateEx(1, 0);
				}
				break;
			}
		}
	}
	
	private void dropArkKey(Player player, Npc npc, int divisor, int progress, int key, int relic, String message)
	{
		final QuestState st = getQuestState(player, false);
		if ((st == null) || !st.isStarted() || (st.getMemoState() >= 8) || hasAtLeastOneQuestItem(player, key, relic))
		{
			return;
		}
		
		final int memoStateEx = st.getMemoStateEx(1);
		if (((memoStateEx % divisor) / progress) != 1)
		{
			return;
		}
		
		st.setMemoStateEx(1, memoStateEx + progress);
		giveItems(player, key, 1);
		playSound(player, QuestSound.ITEMSOUND_QUEST_ITEMGET);
		npc.broadcastSay(ChatType.GENERAL, message);
	}
	
	private void soakWhiteFabric(Player player, Npc npc, int points)
	{
		final Player member = getRandomFabricHolder(player, npc, 12, 13);
		if (member == null)
		{
			return;
		}
		
		final QuestState st = getQuestState(member, false);
		final int memoStateEx = st.getMemoStateEx(1) + points;
		st.setMemoStateEx(1, memoStateEx);
		if (st.isMemoState(12))
		{
			if ((memoStateEx + points) > 15000)
			{
				takeItems(member, WHITE_FABRIC, 1);
				giveItems(member, BLOODED_FABRIC, 1);
				st.exitQuest(true, true);
			}
		}
		else if ((memoStateEx + points) > 25000)
		{
			takeItems(member, WHITE_FABRIC, 1);
			giveItems(member, BLOODED_FABRIC, 1);
			playSound(member, QuestSound.ITEMSOUND_QUEST_MIDDLE);
			st.setMemoState(14);
		}
	}
	
	private Player getRandomFabricHolder(Player player, Npc npc, int memoState, int otherMemoState)
	{
		final Party party = player.getParty();
		final List<Player> members = new ArrayList<>();
		for (Player member : (party == null) ? List.of(player) : party.getMembers())
		{
			final QuestState st = getQuestState(member, false);
			if ((st != null) && st.isStarted() && (st.isMemoState(memoState) || st.isMemoState(otherMemoState)) && hasQuestItems(member, WHITE_FABRIC) && member.isInsideRadius3D(npc, 1500))
			{
				members.add(member);
			}
		}
		
		return members.isEmpty() ? null : members.get(getRandom(members.size()));
	}
}
