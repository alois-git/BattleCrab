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
package quests.Q00646_SignsOfRevolt;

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
 * Signs of Revolt (646)<br>
 * NOTE: This quest is no longer available since Gracia Epilogue
 */
public class Q00646_SignsOfRevolt extends Quest
{
	// NPC
	private static final int TORRANT = 32016;
	
	// Item
	private static final int CURSED_DOLL = 8087;
	
	// The chance out of 1000 of the doll dropping.
	private static final Map<Integer, Integer> MOBS = new HashMap<>();
	static
	{
		MOBS.put(22029, 722); // Ragna Orc
		MOBS.put(22030, 755); // Ragna Orc Shaman
		MOBS.put(22031, 695); // Ragna Orc Archer
		MOBS.put(22032, 874); // Ragna Orc Warrior
		MOBS.put(22033, 119); // Ragna Orc Mage
		MOBS.put(22034, 26); // Ragna Orc Mage
		MOBS.put(22035, 119); // Ragna Orc Mage
		MOBS.put(22036, 788); // Ragna Orc Mage
		MOBS.put(22037, 868); // Ragna Orc Healer
		MOBS.put(22038, 40); // Ragna Orc Hero
		MOBS.put(22039, 86); // Ragna Orc Commander
		MOBS.put(22040, 834); // Ragna Orc Sniper
		MOBS.put(22041, 391); // Ragna Orc Sorcerer
		MOBS.put(22042, 272); // Ragna Orc Sorcerer
		MOBS.put(22043, 391); // Ragna Orc Sorcerer
		MOBS.put(22044, 980); // Ragna Orc Sorcerer
		MOBS.put(22045, 298); // Dark Corpse
		MOBS.put(22047, 285); // Guardian of the Ghost Town
		MOBS.put(22049, 371); // Varangka's Succubus
	}
	
	// Rewards
	private static final int[][] REWARDS =
	{
		// @formatter:off
		{1880, 9},
		{1881, 12},
		{1882, 20},
		{57, 21600}
		// @formatter:on
	};
	
	public Q00646_SignsOfRevolt()
	{
		super(646, "Signs of Revolt");
		registerQuestItems(CURSED_DOLL);
		addStartNpc(TORRANT);
		addTalkId(TORRANT);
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
		
		if (event.equals("32016-03.htm") && st.isCreated() && (player.getLevel() >= 40))
		{
			st.startQuest();
		}
		else if (StringUtil.isNumeric(event) && st.isCond(2) && (Integer.parseInt(event) >= 0) && (Integer.parseInt(event) < 4))
		{
			htmltext = "32016-07.htm";
			takeItems(player, CURSED_DOLL, -1);
			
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
				htmltext = (player.getLevel() < 40) ? "32016-02.htm" : "32016-01.htm";
				break;
			}
			case State.STARTED:
			{
				final int cond = st.getCond();
				if (cond == 1)
				{
					htmltext = "32016-04.htm";
				}
				else if (cond == 2)
				{
					htmltext = "32016-05.htm";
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
			giveItems(partyMember, CURSED_DOLL, 1);
			if (getQuestItemsCount(partyMember, CURSED_DOLL) < 180)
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
