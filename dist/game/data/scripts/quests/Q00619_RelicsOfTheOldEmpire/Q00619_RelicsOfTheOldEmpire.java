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
package quests.Q00619_RelicsOfTheOldEmpire;

import java.util.HashMap;
import java.util.Map;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.mechanics.script.QuestSound;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.script.State;

/**
 * Relics of the Old Empire (619)
 */
public class Q00619_RelicsOfTheOldEmpire extends Quest
{
	// NPC
	private static int GHOST_OF_ADVENTURER = 31538;
	
	// Items
	private static int RELICS = 7254;
	private static int ENTRANCE = 7075;
	
	// Rewards ; all S grade weapons recipe (60%)
	private static int[] RECIPES =
	{
		6881,
		6883,
		6885,
		6887,
		6891,
		6893,
		6895,
		6897,
		6899,
		7580
	};
	
	// Relic drops by monster: chance in percent, count on success, count otherwise.
	private static final Map<Integer, int[]> RELIC_DROPS = new HashMap<>();
	static
	{
		RELIC_DROPS.put(18120, new int[]
		{
			38,
			2,
			1
		});
		RELIC_DROPS.put(18121, new int[]
		{
			31,
			2,
			1
		});
		RELIC_DROPS.put(18122, new int[]
		{
			100,
			1,
			1
		});
		RELIC_DROPS.put(18123, new int[]
		{
			38,
			2,
			1
		});
		RELIC_DROPS.put(18124, new int[]
		{
			31,
			2,
			1
		});
		RELIC_DROPS.put(18125, new int[]
		{
			100,
			1,
			1
		});
		RELIC_DROPS.put(18126, new int[]
		{
			38,
			2,
			1
		});
		RELIC_DROPS.put(18127, new int[]
		{
			31,
			2,
			1
		});
		RELIC_DROPS.put(18128, new int[]
		{
			100,
			1,
			1
		});
		RELIC_DROPS.put(18129, new int[]
		{
			38,
			2,
			1
		});
		RELIC_DROPS.put(18130, new int[]
		{
			31,
			2,
			1
		});
		RELIC_DROPS.put(18131, new int[]
		{
			100,
			1,
			1
		});
		RELIC_DROPS.put(18132, new int[]
		{
			41,
			2,
			1
		});
		RELIC_DROPS.put(18133, new int[]
		{
			30,
			2,
			1
		});
		RELIC_DROPS.put(18134, new int[]
		{
			98,
			1,
			0
		});
		RELIC_DROPS.put(18135, new int[]
		{
			30,
			2,
			1
		});
		RELIC_DROPS.put(18136, new int[]
		{
			30,
			2,
			1
		});
		RELIC_DROPS.put(18137, new int[]
		{
			96,
			1,
			0
		});
		RELIC_DROPS.put(18138, new int[]
		{
			29,
			2,
			1
		});
		RELIC_DROPS.put(18139, new int[]
		{
			27,
			2,
			1
		});
		RELIC_DROPS.put(18140, new int[]
		{
			28,
			2,
			1
		});
		RELIC_DROPS.put(18141, new int[]
		{
			64,
			1,
			0
		});
		RELIC_DROPS.put(18142, new int[]
		{
			64,
			1,
			0
		});
		RELIC_DROPS.put(18143, new int[]
		{
			64,
			1,
			0
		});
		RELIC_DROPS.put(18144, new int[]
		{
			64,
			1,
			0
		});
		RELIC_DROPS.put(18145, new int[]
		{
			53,
			1,
			0
		});
		RELIC_DROPS.put(18146, new int[]
		{
			56,
			1,
			0
		});
		RELIC_DROPS.put(18147, new int[]
		{
			51,
			1,
			0
		});
		RELIC_DROPS.put(18148, new int[]
		{
			60,
			1,
			0
		});
		RELIC_DROPS.put(18149, new int[]
		{
			53,
			1,
			0
		});
		RELIC_DROPS.put(18166, new int[]
		{
			99,
			1,
			0
		});
		RELIC_DROPS.put(18167, new int[]
		{
			98,
			1,
			0
		});
		RELIC_DROPS.put(18168, new int[]
		{
			1,
			2,
			1
		});
		RELIC_DROPS.put(18169, new int[]
		{
			97,
			1,
			0
		});
		RELIC_DROPS.put(18170, new int[]
		{
			97,
			1,
			0
		});
		RELIC_DROPS.put(18171, new int[]
		{
			1,
			2,
			1
		});
		RELIC_DROPS.put(18172, new int[]
		{
			96,
			1,
			0
		});
		RELIC_DROPS.put(18173, new int[]
		{
			100,
			1,
			1
		});
		RELIC_DROPS.put(18174, new int[]
		{
			32,
			2,
			1
		});
		RELIC_DROPS.put(18175, new int[]
		{
			1,
			2,
			1
		});
		RELIC_DROPS.put(18176, new int[]
		{
			100,
			1,
			1
		});
		RELIC_DROPS.put(18177, new int[]
		{
			32,
			2,
			1
		});
		RELIC_DROPS.put(18178, new int[]
		{
			1,
			2,
			1
		});
		RELIC_DROPS.put(18179, new int[]
		{
			100,
			1,
			1
		});
		RELIC_DROPS.put(18180, new int[]
		{
			32,
			2,
			1
		});
		RELIC_DROPS.put(18181, new int[]
		{
			1,
			2,
			1
		});
		RELIC_DROPS.put(18182, new int[]
		{
			100,
			1,
			1
		});
		RELIC_DROPS.put(18183, new int[]
		{
			32,
			2,
			1
		});
		RELIC_DROPS.put(18184, new int[]
		{
			1,
			2,
			1
		});
		RELIC_DROPS.put(18185, new int[]
		{
			33,
			2,
			1
		});
		RELIC_DROPS.put(18186, new int[]
		{
			34,
			2,
			1
		});
		RELIC_DROPS.put(18187, new int[]
		{
			30,
			2,
			1
		});
		RELIC_DROPS.put(18188, new int[]
		{
			98,
			1,
			0
		});
		RELIC_DROPS.put(18189, new int[]
		{
			30,
			2,
			1
		});
		RELIC_DROPS.put(18190, new int[]
		{
			30,
			2,
			1
		});
		RELIC_DROPS.put(18191, new int[]
		{
			96,
			1,
			0
		});
		RELIC_DROPS.put(18192, new int[]
		{
			29,
			2,
			1
		});
		RELIC_DROPS.put(18193, new int[]
		{
			27,
			2,
			1
		});
		RELIC_DROPS.put(18194, new int[]
		{
			28,
			2,
			1
		});
		RELIC_DROPS.put(18195, new int[]
		{
			98,
			1,
			0
		});
		RELIC_DROPS.put(18212, new int[]
		{
			10,
			6,
			5
		});
		RELIC_DROPS.put(18213, new int[]
		{
			10,
			6,
			5
		});
		RELIC_DROPS.put(18214, new int[]
		{
			10,
			6,
			5
		});
		RELIC_DROPS.put(18215, new int[]
		{
			10,
			6,
			5
		});
		RELIC_DROPS.put(18216, new int[]
		{
			10,
			6,
			5
		});
		RELIC_DROPS.put(18217, new int[]
		{
			10,
			6,
			5
		});
		RELIC_DROPS.put(18218, new int[]
		{
			10,
			6,
			5
		});
		RELIC_DROPS.put(18219, new int[]
		{
			10,
			6,
			5
		});
		RELIC_DROPS.put(18220, new int[]
		{
			34,
			2,
			1
		});
		RELIC_DROPS.put(18221, new int[]
		{
			38,
			2,
			1
		});
		RELIC_DROPS.put(18222, new int[]
		{
			31,
			2,
			1
		});
		RELIC_DROPS.put(18223, new int[]
		{
			98,
			1,
			0
		});
		RELIC_DROPS.put(18224, new int[]
		{
			32,
			2,
			1
		});
		RELIC_DROPS.put(18225, new int[]
		{
			31,
			2,
			1
		});
		RELIC_DROPS.put(18226, new int[]
		{
			96,
			1,
			0
		});
		RELIC_DROPS.put(18227, new int[]
		{
			66,
			2,
			1
		});
		RELIC_DROPS.put(18228, new int[]
		{
			25,
			2,
			1
		});
		RELIC_DROPS.put(18229, new int[]
		{
			28,
			2,
			1
		});
		RELIC_DROPS.put(18230, new int[]
		{
			53,
			1,
			0
		});
		RELIC_DROPS.put(21396, new int[]
		{
			36,
			1,
			0
		});
		RELIC_DROPS.put(21397, new int[]
		{
			39,
			1,
			0
		});
		RELIC_DROPS.put(21398, new int[]
		{
			48,
			1,
			0
		});
		RELIC_DROPS.put(21399, new int[]
		{
			62,
			1,
			0
		});
		RELIC_DROPS.put(21400, new int[]
		{
			42,
			1,
			0
		});
		RELIC_DROPS.put(21401, new int[]
		{
			48,
			1,
			0
		});
		RELIC_DROPS.put(21402, new int[]
		{
			47,
			1,
			0
		});
		RELIC_DROPS.put(21403, new int[]
		{
			49,
			1,
			0
		});
		RELIC_DROPS.put(21404, new int[]
		{
			34,
			1,
			0
		});
		RELIC_DROPS.put(21405, new int[]
		{
			36,
			1,
			0
		});
		RELIC_DROPS.put(21406, new int[]
		{
			61,
			1,
			0
		});
		RELIC_DROPS.put(21407, new int[]
		{
			60,
			1,
			0
		});
		RELIC_DROPS.put(21408, new int[]
		{
			70,
			1,
			0
		});
		RELIC_DROPS.put(21409, new int[]
		{
			70,
			1,
			0
		});
		RELIC_DROPS.put(21410, new int[]
		{
			45,
			1,
			0
		});
		RELIC_DROPS.put(21411, new int[]
		{
			46,
			1,
			0
		});
		RELIC_DROPS.put(21412, new int[]
		{
			52,
			1,
			0
		});
		RELIC_DROPS.put(21413, new int[]
		{
			52,
			1,
			0
		});
		RELIC_DROPS.put(21414, new int[]
		{
			51,
			1,
			0
		});
		RELIC_DROPS.put(21415, new int[]
		{
			51,
			1,
			0
		});
		RELIC_DROPS.put(21416, new int[]
		{
			83,
			1,
			0
		});
		RELIC_DROPS.put(21417, new int[]
		{
			83,
			1,
			0
		});
		RELIC_DROPS.put(21418, new int[]
		{
			43,
			1,
			0
		});
		RELIC_DROPS.put(21419, new int[]
		{
			36,
			1,
			0
		});
		RELIC_DROPS.put(21420, new int[]
		{
			63,
			1,
			0
		});
		RELIC_DROPS.put(21421, new int[]
		{
			53,
			1,
			0
		});
		RELIC_DROPS.put(21422, new int[]
		{
			68,
			1,
			0
		});
		RELIC_DROPS.put(21423, new int[]
		{
			69,
			1,
			0
		});
		RELIC_DROPS.put(21424, new int[]
		{
			89,
			1,
			0
		});
		RELIC_DROPS.put(21425, new int[]
		{
			69,
			1,
			0
		});
		RELIC_DROPS.put(21426, new int[]
		{
			38,
			1,
			0
		});
		RELIC_DROPS.put(21427, new int[]
		{
			49,
			1,
			0
		});
		RELIC_DROPS.put(21428, new int[]
		{
			55,
			1,
			0
		});
		RELIC_DROPS.put(21429, new int[]
		{
			65,
			1,
			0
		});
		RELIC_DROPS.put(21430, new int[]
		{
			70,
			1,
			0
		});
		RELIC_DROPS.put(21431, new int[]
		{
			91,
			1,
			0
		});
		RELIC_DROPS.put(21432, new int[]
		{
			56,
			2,
			1
		});
		RELIC_DROPS.put(21433, new int[]
		{
			66,
			1,
			0
		});
		RELIC_DROPS.put(21434, new int[]
		{
			35,
			2,
			1
		});
		RELIC_DROPS.put(21435, new int[]
		{
			67,
			1,
			0
		});
		RELIC_DROPS.put(21436, new int[]
		{
			67,
			1,
			0
		});
		RELIC_DROPS.put(21437, new int[]
		{
			17,
			1,
			0
		});
		RELIC_DROPS.put(21798, new int[]
		{
			36,
			1,
			0
		});
		RELIC_DROPS.put(21799, new int[]
		{
			52,
			1,
			0
		});
		RELIC_DROPS.put(21800, new int[]
		{
			31,
			1,
			0
		});
	}
	
	public Q00619_RelicsOfTheOldEmpire()
	{
		super(619, "Relics of the Old Empire");
		registerQuestItems(RELICS);
		addStartNpc(GHOST_OF_ADVENTURER);
		addTalkId(GHOST_OF_ADVENTURER);
		for (int id = 21396; id <= 21437; id++)
		{
			// IT monsters
			addKillId(id);
		}
		
		// monsters at IT entrance
		addKillId(21798, 21799, 21800);
		for (int id = 18120; id <= 18256; id++)
		{
			// Sepulchers monsters
			addKillId(id);
		}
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
			case "31538-03.htm":
			{
				if (!st.isCreated() || (player.getLevel() < 74))
				{
					break;
				}
				
				st.startQuest();
				break;
			}
			case "31538-09.htm":
			{
				if (getQuestItemsCount(player, RELICS) >= 1000)
				{
					htmltext = "31538-09.htm";
					takeItems(player, RELICS, 1000);
					giveItems(player, getRandomEntry(RECIPES), 1);
				}
				else
				{
					htmltext = "31538-06.htm";
				}
				break;
			}
			case "31538-10.htm":
			{
				if (!st.isStarted())
				{
					break;
				}
				
				st.exitQuest(true, true);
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
		
		switch (st.getState())
		{
			case State.CREATED:
			{
				htmltext = (player.getLevel() < 74) ? "31538-02.htm" : "31538-01.htm";
				break;
			}
			case State.STARTED:
			{
				if (getQuestItemsCount(player, RELICS) >= 1000)
				{
					htmltext = "31538-04.htm";
				}
				else if (hasQuestItems(player, ENTRANCE))
				{
					htmltext = "31538-06.htm";
				}
				else
				{
					htmltext = "31538-07.htm";
				}
				break;
			}
		}
		
		return htmltext;
	}
	
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		final QuestState qs = getRandomPartyMemberState(killer, -1, 3, npc);
		if ((qs == null) || !qs.isStarted())
		{
			return;
		}
		
		final Player partyMember = qs.getPlayer();
		final int[] relicDrop = RELIC_DROPS.get(npc.getId());
		if (relicDrop == null)
		{
			// No retail drop rule for these Four Sepulchers npcs, the previous rule is kept.
			giveItemRandomly(partyMember, npc, RELICS, 1, 0, 1, true);
			if (getRandom(100) < 30)
			{
				giveItemRandomly(partyMember, npc, ENTRANCE, 1, 0, 1, true);
			}
			
			return;
		}
		
		final int count = getRandom(100) < relicDrop[0] ? relicDrop[1] : relicDrop[2];
		if (count > 0)
		{
			giveItems(partyMember, RELICS, count);
			playSound(partyMember, QuestSound.ITEMSOUND_QUEST_ITEMGET);
		}
		
		// Imperial Tomb monsters also give the entrance pass, once in 30 kills.
		if ((npc.getId() >= 21396) && (getRandom(30) == 0))
		{
			giveItems(partyMember, ENTRANCE, 1);
			playSound(partyMember, QuestSound.ITEMSOUND_QUEST_ITEMGET);
		}
	}
}
