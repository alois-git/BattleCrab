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
package quests.Q00655_AGrandPlanForTamingWildBeasts;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.clan.Clan;
import org.l2jmobius.gameserver.managers.CHSiegeManager;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.script.State;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.SiegableHall;

/**
 * A Grand Plan for Taming Wild Beasts (655)
 * @author LordWinter, Mobius
 */
public class Q00655_AGrandPlanForTamingWildBeasts extends Quest
{
	private static final int MESSENGER = 35627;
	
	private static final int STONE = 8084;
	private static final int TRAINER_LICENSE = 8293;
	
	private static final int MIN_CLAN_LEVEL = 4;
	
	private static final SiegableHall BEAST_STRONGHOLD = CHSiegeManager.getInstance().getSiegableHall(63);
	
	public Q00655_AGrandPlanForTamingWildBeasts()
	{
		super(655, "A Grand Plan for Taming Wild Beasts");
		
		addStartNpc(MESSENGER);
		addTalkId(MESSENGER);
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
					htmltext = "35627-05.htm";
				}
				else if (clan.getLevel() < MIN_CLAN_LEVEL)
				{
					htmltext = "35627-06.htm";
				}
				else if (clan.getHideoutId() > 0)
				{
					htmltext = "35627-04.htm";
				}
				else if (!isRegistrationOpen())
				{
					htmltext = "35627-07.htm";
				}
				else if (BEAST_STRONGHOLD.getSiege().getAttackers().size() >= 5)
				{
					htmltext = "35627-00.htm";
				}
				else
				{
					htmltext = "35627-01.htm";
					st.startQuest();
				}
				break;
			}
			case State.STARTED:
			{
				if (getQuestItemsCount(player, STONE) < 10)
				{
					htmltext = "35627-02.htm";
				}
				else
				{
					takeItems(player, STONE, 10);
					giveItems(player, TRAINER_LICENSE, 1);
					st.exitQuest(true, true);
					htmltext = "35627-03.htm";
				}
				break;
			}
		}
		
		return htmltext;
	}
	
	/**
	 * The qualifying test only runs in the last hour before Wild Beast Reserve registration ends.
	 * @return {@code true} while the test can be taken, {@code false} otherwise.
	 */
	private static boolean isRegistrationOpen()
	{
		return BEAST_STRONGHOLD.isRegistering() && ((BEAST_STRONGHOLD.getNextSiegeTime() - System.currentTimeMillis()) <= 7200000);
	}
	
	/**
	 * Gives a Crystal of Purity to the clan leader on this quest when a member of a level 4 or higher clan tames a beast within 2000 of the leader.
	 * @param player the player who tamed the beast
	 */
	public static void checkCrystalofPurity(Player player)
	{
		final Clan clan = player.getClan();
		if ((clan == null) || (clan.getLevel() < MIN_CLAN_LEVEL))
		{
			return;
		}
		
		final Player leader = clan.getLeader().getPlayer();
		if ((leader == null) || !leader.isInsideRadius3D(player, 2000))
		{
			return;
		}
		
		final QuestState st = leader.getQuestState(Q00655_AGrandPlanForTamingWildBeasts.class.getSimpleName());
		if ((st != null) && st.isCond(1) && (getQuestItemsCount(leader, STONE) < 10))
		{
			giveItems(leader, STONE, 1);
		}
	}
}
