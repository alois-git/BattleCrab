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
package quests.Q00659_IdRatherBeCollectingFairyBreath;

import java.util.HashMap;
import java.util.Map;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.mechanics.script.QuestSound;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.script.State;

/**
 * I'd Rather Be Collecting Fairy Breath (659)
 */
public class Q00659_IdRatherBeCollectingFairyBreath extends Quest
{
	// NPCs
	private static final int GALATEA = 30634;
	
	// Monsters and their chance out of 100 of dropping Fairy Breath
	private static final Map<Integer, Integer> MOBS = new HashMap<>();
	static
	{
		MOBS.put(20078, 98); // Whispering Wind
		MOBS.put(21023, 82); // Sobbing Wind
		MOBS.put(21024, 86); // Babbling Wind
		MOBS.put(21025, 90); // Giggling Wind
		MOBS.put(21026, 96); // Singing Wind
	}
	
	// Item
	private static final int FAIRY_BREATH = 8286;
	
	public Q00659_IdRatherBeCollectingFairyBreath()
	{
		super(659, "I'd Rather Be Collecting Fairy Breath");
		registerQuestItems(FAIRY_BREATH);
		addStartNpc(GALATEA);
		addTalkId(GALATEA);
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
		
		switch (event)
		{
			case "30634-03.htm":
			{
				if (!st.isCreated() || (player.getLevel() < 26))
				{
					break;
				}
				
				st.startQuest();
				break;
			}
			case "30634-06.htm":
			{
				final int count = getQuestItemsCount(player, FAIRY_BREATH);
				if (count > 0)
				{
					takeItems(player, FAIRY_BREATH, count);
					if (count < 10)
					{
						giveAdena(player, count * 50, true);
					}
					else
					{
						giveAdena(player, (count * 50) + 5365, true);
					}
				}
				break;
			}
			case "30634-08.htm":
			{
				if (!st.isStarted())
				{
					break;
				}
				
				st.exitQuest(true);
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
				htmltext = (player.getLevel() < 26) ? "30634-01.htm" : "30634-02.htm";
				break;
			}
			case State.STARTED:
			{
				htmltext = (!hasQuestItems(player, FAIRY_BREATH)) ? "30634-04.htm" : "30634-05.htm";
				break;
			}
		}
		
		return htmltext;
	}
	
	@Override
	public void onKill(Npc npc, Player player, boolean isPet)
	{
		final QuestState qs = getRandomPartyMemberState(player, -1, 3, npc);
		if ((qs != null) && (getRandom(100) < MOBS.get(npc.getId())))
		{
			giveItems(qs.getPlayer(), FAIRY_BREATH, 1);
			playSound(qs.getPlayer(), QuestSound.ITEMSOUND_QUEST_ITEMGET);
		}
	}
}
