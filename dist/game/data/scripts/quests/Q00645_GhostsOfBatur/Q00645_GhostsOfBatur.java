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
package quests.Q00645_GhostsOfBatur;

import java.util.HashMap;
import java.util.Map;

import org.l2jmobius.commons.util.StringUtil;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.mechanics.script.QuestSound;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.script.State;

/**
 * Ghosts of Batur (645)
 */
public class Q00645_GhostsOfBatur extends Quest
{
	// NPC
	private static final int KARUDA = 32017;
	
	// Item
	private static final int CURSED_GRAVE_GOODS = 8089;
	private static final int GOODS_COUNT = 180;
	
	// Monsters and their chance out of 1000 of dropping Cursed Grave Goods
	private static final Map<Integer, Integer> MOBS = new HashMap<>();
	static
	{
		MOBS.put(22007, 828); // Ghost of a Soldier
		MOBS.put(22009, 922); // Ghost of a Loyal Vassal
		MOBS.put(22010, 984); // Ghost of a General
		MOBS.put(22011, 1000); // Ghost of a Batur Chief
		MOBS.put(22012, 1000); // Ghost of a Batur Chief
		MOBS.put(22013, 1000); // Ghost of a Morek Chief
		MOBS.put(22014, 1000); // Ghost of a Morek Chief
		MOBS.put(22015, 1000); // Ghost of a Turka Chief
		MOBS.put(22016, 1000); // Ghost of a Turka Chief
	}
	
	// Rewards
	private static final int[][] REWARDS =
	{
		// @formatter:off
		{1878, 18},
		{1879, 7},
		{1880, 4},
		{1881, 6},
		{1882, 10},
		{1883, 2}
		// @formatter:on
	};
	
	public Q00645_GhostsOfBatur()
	{
		super(645, "Ghosts of Batur");
		addStartNpc(KARUDA);
		addTalkId(KARUDA);
		addKillId(MOBS.keySet());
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
		
		if (event.equals("32017-03.htm") && st.isCreated() && (player.getLevel() >= 23))
		{
			st.startQuest();
		}
		else if (StringUtil.isNumeric(event) && st.isCond(2) && (Integer.parseInt(event) >= 0) && (Integer.parseInt(event) < 6))
		{
			htmltext = "32017-07.htm";
			takeItems(player, CURSED_GRAVE_GOODS, -1);
			
			final int[] reward = REWARDS[Integer.parseInt(event)];
			giveItems(player, reward[0], reward[1]);
			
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
				htmltext = (player.getLevel() < 23) ? "32017-02.htm" : "32017-01.htm";
				break;
			}
			case State.STARTED:
			{
				final int cond = st.getCond();
				if (cond == 1)
				{
					htmltext = "32017-04.htm";
				}
				else if (cond == 2)
				{
					htmltext = "32017-05.htm";
				}
				break;
			}
		}
		
		return htmltext;
	}
	
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		final QuestState qs = getRandomPartyMemberState(killer, 1, 3, npc);
		if ((qs == null) || (getRandom(1000) >= MOBS.get(npc.getId())))
		{
			return;
		}
		
		final Player player = qs.getPlayer();
		final int count = ((npc.getId() >= 22011) && (getRandom(1000) < 125)) ? 2 : 1;
		final int owned = getQuestItemsCount(player, CURSED_GRAVE_GOODS);
		if ((owned + count) >= GOODS_COUNT)
		{
			giveItems(player, CURSED_GRAVE_GOODS, GOODS_COUNT - owned);
			qs.setCond(2, true);
		}
		else
		{
			giveItems(player, CURSED_GRAVE_GOODS, count);
			playSound(player, QuestSound.ITEMSOUND_QUEST_ITEMGET);
		}
	}
}
