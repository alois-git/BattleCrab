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
package quests.Q00647_InfluxOfMachines;

import java.util.HashMap;
import java.util.Map;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.mechanics.script.QuestSound;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.script.State;

/**
 * Influx of Machines (647)
 */
public class Q00647_InfluxOfMachines extends Quest
{
	// NPC
	private static final int GUTENHAGEN = 32069;
	
	// Item
	private static final int DESTROYED_GOLEM_SHARD = 8100;
	
	// The chance out of 1000 of the shard dropping.
	private static final Map<Integer, Integer> MOBS = new HashMap<>();
	static
	{
		MOBS.put(22052, 338); // Menacing Jackhammer Golem
		MOBS.put(22053, 331); // Horrifying Cannon Golem I
		MOBS.put(22054, 342); // Horrifying Cannon Golem IV
		MOBS.put(22055, 369); // Cruel Vice Golem
		MOBS.put(22056, 331); // Probe Golem Champion I
		MOBS.put(22058, 400); // Horrifying Excavator Golem III
		MOBS.put(22059, 1000); // Bloodthirsty Ginzu Golem VII
		MOBS.put(22060, 929); // Horrifying Cannon Golem
		MOBS.put(22061, 592); // Horrifying Cannon Golem III
		MOBS.put(22062, 860); // Horrifying Jackhammer Golem
		MOBS.put(22063, 1000); // Ginzu Golem Prodigy X
		MOBS.put(22064, 1000); // Bloodthirsty Ginzu Golem II
		MOBS.put(22065, 1000); // Horrifying Ginzu Golem V
		MOBS.put(22066, 619); // Horrifying Cannon Golem VI
		MOBS.put(22067, 619); // Horrifying Cannon Golem VI
		MOBS.put(22068, 619); // Horrifying Cannon Golem VI
		MOBS.put(22069, 619); // Horrifying Cannon Golem VI
		MOBS.put(22070, 619); // Horrifying Cannon Golem VI
		MOBS.put(22071, 619); // Horrifying Cannon Golem VI
		MOBS.put(22072, 619); // Horrifying Cannon Golem VI
		MOBS.put(22073, 619); // Horrifying Cannon Golem VI
		MOBS.put(22074, 967); // Epic Cannon Golem
		MOBS.put(22075, 617); // Epic Cannon Golem Adjunct
		MOBS.put(22076, 1000); // Deadly Ginzu Golem V
		MOBS.put(22077, 1000); // Horrifying Ginzu Golem VIII
		MOBS.put(22078, 1000); // Deadly Ginzu Golem VIII
	}
	
	// Recipe rewards, retail Rand(90) upper bound and recipe.
	private static final int[][] REWARDS =
	{
		// @formatter:off
		{ 10, 4967 }, // Recipe: Sword of Valhalla (60%)
		{ 20, 4968 }, // Recipe: Kris (60%)
		{ 30, 4970 }, // Recipe: Arthro Nail (60%)
		{ 40, 4971 }, // Recipe: Dark Elven Long Bow (60%)
		{ 50, 4963 }, // Recipe: Great Sword (60%)
		{ 60, 4966 }, // Recipe: Keshanberk (60%)
		{ 70, 8310 }, // Recipe: Spell Breaker (60%)
		{ 80, 8322 }, // Recipe: Ice Storm Hammer (60%)
		{ 89, 4965 }, // Recipe: Sprite's Staff (60%)
		// @formatter:off
	};
	
	public Q00647_InfluxOfMachines()
	{
		super(647, "Influx of Machines");
		registerQuestItems(DESTROYED_GOLEM_SHARD);
		addStartNpc(GUTENHAGEN);
		addTalkId(GUTENHAGEN);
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
		
		if (event.equals("32069-02.htm") && st.isCreated() && (player.getLevel() >= 46))
		{
			st.startQuest();
		}
		else if (event.equals("32069-06.htm") && st.isCond(2))
		{
			takeItems(player, DESTROYED_GOLEM_SHARD, -1);
			final int roll = getRandom(90);
			for (int[] reward : REWARDS)
			{
				if (roll <= reward[0])
				{
					giveItems(player, reward[1], 1);
					break;
				}
			}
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
				htmltext = (player.getLevel() < 46) ? "32069-03.htm" : "32069-01.htm";
				break;
			}
			case State.STARTED:
			{
				final int cond = st.getCond();
				if (cond == 1)
				{
					htmltext = "32069-04.htm";
				}
				else if (cond == 2)
				{
					htmltext = "32069-05.htm";
				}
				break;
			}
		}
		
		return htmltext;
	}
	
	@Override
	public void onKill(Npc npc, Player player, boolean isPet)
	{
		final QuestState qs = getRandomPartyMemberState(player, 1, 3, npc);
		if (qs == null)
		{
			return;
		}
		
		final Player partyMember = qs.getPlayer();
		final QuestState st = getQuestState(partyMember, false);
		if (st == null)
		{
			return;
		}
		
		if (getRandom(1000) < MOBS.get(npc.getId()))
		{
			giveItems(partyMember, DESTROYED_GOLEM_SHARD, 1);
			if (getQuestItemsCount(partyMember, DESTROYED_GOLEM_SHARD) < 500)
			{
				playSound(partyMember, QuestSound.ITEMSOUND_QUEST_ITEMGET);
			}
			else
			{
				st.setCond(2, true);
			}
		}
	}
}
