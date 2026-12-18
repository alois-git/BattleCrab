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
package quests.Q00504_CompetitionForTheBanditStronghold;

import java.util.Map;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.clan.Clan;
import org.l2jmobius.gameserver.managers.CHSiegeManager;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.mechanics.script.QuestSound;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.script.State;
import org.l2jmobius.gameserver.mechanics.siege.SiegeClan;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.SiegableHall;

/**
 * @author LordWinter
 */
public final class Q00504_CompetitionForTheBanditStronghold extends Quest
{
	private static final int MESSENGER = 35437;
	
	private static final int TARLK_AMULET = 4332;
	private static final int TROPHY_OF_ALLIANCE = 5009;
	
	private static final int CLAN_MIN_LEVEL = 4;
	
	private static final int[] MOBS =
	{
		20570,
		20571,
		20572,
		20573,
		20574
	};
	
	private static final SiegableHall BANDIT_STRONGHOLD = CHSiegeManager.getInstance().getSiegableHall(35);
	
	public Q00504_CompetitionForTheBanditStronghold()
	{
		super(504, "Competition for the Bandit Stronghold");
		
		addStartNpc(MESSENGER);
		addTalkId(MESSENGER);
		
		for (int mob : MOBS)
		{
			addKillId(mob);
		}
	}
	
	@Override
	public String onTalk(Npc npc, Player player)
	{
		String htmltext = getNoQuestMsg(player);
		final QuestState st = getQuestState(player, true);
		if (st == null)
		{
			return htmltext;
		}
		
		switch (st.getState())
		{
			case State.CREATED:
			{
				final Clan clan = player.getClan();
				if ((clan == null) || !player.isClanLeader())
				{
					htmltext = "35437-05.htm";
				}
				else if (clan.getLevel() < CLAN_MIN_LEVEL)
				{
					htmltext = "35437-04.htm";
				}
				else if ((clan.getHideoutId() > 0) || (clan.getCastleId() > 0))
				{
					htmltext = "35437-10.htm";
				}
				// The tryouts only run in the hour before the battle.
				else if (!BANDIT_STRONGHOLD.isWaitingBattle())
				{
					htmltext = getHtm(player, "35437-06.htm").replace("%nextSiege%", BANDIT_STRONGHOLD.getSiegeDate().getTime().toString());
				}
				else if (getChallengerCount() >= 5)
				{
					htmltext = "35437-00.htm";
				}
				else
				{
					htmltext = "35437-01.htm";
					st.startQuest();
					st.set("siege", String.valueOf(BANDIT_STRONGHOLD.getNextSiegeTime()));
				}
				break;
			}
			case State.STARTED:
			{
				// The quest only counts for the battle it was taken for, a stale one starts over.
				if (!String.valueOf(BANDIT_STRONGHOLD.getNextSiegeTime()).equals(st.get("siege")))
				{
					takeItems(player, TARLK_AMULET, -1);
					takeItems(player, TROPHY_OF_ALLIANCE, -1);
					st.exitQuest(true);
					return onTalk(npc, player);
				}
				
				if (hasQuestItems(player, TROPHY_OF_ALLIANCE))
				{
					htmltext = "35437-03.htm";
				}
				else if (getQuestItemsCount(player, TARLK_AMULET) < 30)
				{
					htmltext = "35437-02.htm";
				}
				else
				{
					takeItems(player, TARLK_AMULET, 30);
					rewardItems(player, TROPHY_OF_ALLIANCE, 1);
					htmltext = "35437-03.htm";
				}
				break;
			}
		}
		
		return htmltext;
	}
	
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		// Clan quest items only drop for the character's own killing blow, not a pet's or servitor's.
		if (isSummon)
		{
			return;
		}
		
		final QuestState st = getQuestState(killer, false);
		if ((st == null) || !st.isStarted() || hasQuestItems(killer, TROPHY_OF_ALLIANCE) || (getRandom(10) >= 6))
		{
			return;
		}
		
		final int amulets = getQuestItemsCount(killer, TARLK_AMULET);
		if (amulets < 30)
		{
			giveItems(killer, TARLK_AMULET, 1);
			playSound(killer, (amulets == 29) ? QuestSound.ITEMSOUND_QUEST_MIDDLE : QuestSound.ITEMSOUND_QUEST_ITEMGET);
		}
	}
	
	/**
	 * @return the number of clans registered for the battle other than the owner clan
	 */
	private static int getChallengerCount()
	{
		final Map<Integer, SiegeClan> attackers = BANDIT_STRONGHOLD.getSiege().getAttackers();
		return attackers.size() - (attackers.containsKey(BANDIT_STRONGHOLD.getOwnerId()) ? 1 : 0);
	}
}
