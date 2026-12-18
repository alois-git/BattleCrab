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
package quests.Q00343_UnderTheShadowOfTheIvoryTower;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.mechanics.script.QuestSound;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.util.ArrayUtil;

/**
 * Under The Shadow Of The Ivory Tower (343)
 * @author Mobius
 */
public class Q00343_UnderTheShadowOfTheIvoryTower extends Quest
{
	// NPCs
	private static final int CEMA = 30834;
	private static final int ICARUS = 30835;
	private static final int MARSHA = 30934;
	private static final int TRUMPIN = 30935;
	private static final int[] MONSTERS =
	{
		20563, // Manashen Gargoyle
		20564, // Enchanted Monster Eye
		20565, // Enchanted Stone Golem
		20566, // Enchanted Iron Golem
	};
	
	// Items
	private static final int ORB = 4364;
	private static final int ECTOPLASM = 4365;
	
	// Misc
	private static final int MIN_LEVEL = 40;
	private static final int ORB_PRICE = 120;
	private static final int MAX_GAMES = 25;
	private static final int[] WIZARDS =
	{
		10, // Mystic
		11, // Wizard
		12, // Sorcerer
		13, // Necromancer
		14, // Warlock
		25, // Elven Mystic
		26, // Elven Wizard
		27, // Spellsinger
		28, // Elemental Summoner
		38, // Dark Mystic
		39, // Dark Wizard
		40, // Spellhowler
		41, // Phantom Summoner
		94, // Archmage
		95, // Soultaker
		96, // Arcana Lord
		103, // Mystic Muse
		104, // Elemental Master
		110, // Storm Screamer
		111, // Spectral Master
	};
	
	public Q00343_UnderTheShadowOfTheIvoryTower()
	{
		super(343, "Under the Shadow of the Ivory Tower");
		addStartNpc(CEMA);
		addTalkId(CEMA, ICARUS, MARSHA, TRUMPIN);
		addKillId(MONSTERS);
		registerQuestItems(ORB);
	}
	
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		final QuestState st = getQuestState(player, false);
		if ((st == null) || !isWizard(player))
		{
			return null;
		}
		
		String htmltext = event;
		switch (event)
		{
			case "30834-04.htm":
			case "30834-04a.htm":
			{
				if (!st.isCreated() || (player.getLevel() < MIN_LEVEL))
				{
					htmltext = null;
				}
				break;
			}
			case "accept":
			{
				if (!st.isCreated() || (player.getLevel() < MIN_LEVEL))
				{
					return null;
				}
				
				st.startQuest();
				st.set("games", "0");
				htmltext = "30834-05.htm";
				break;
			}
			case "sell":
			{
				if (!st.isStarted())
				{
					return null;
				}
				
				final int orbs = getQuestItemsCount(player, ORB);
				if (orbs < 1)
				{
					htmltext = "30834-08a.htm";
					break;
				}
				
				takeItems(player, ORB, -1);
				giveAdena(player, orbs * ORB_PRICE, true);
				htmltext = "30834-08.htm";
				break;
			}
			case "quit":
			{
				if (!st.isStarted())
				{
					return null;
				}
				
				st.exitQuest(true, true);
				htmltext = "30834-11.htm";
				break;
			}
			case "give":
			{
				if (!st.isStarted())
				{
					return null;
				}
				
				if (!hasQuestItems(player, ECTOPLASM))
				{
					htmltext = "30835-02.htm";
					break;
				}
				
				takeItems(player, ECTOPLASM, 1);
				giveIcarusReward(player);
				htmltext = "30835-03.htm";
				break;
			}
			case "play":
			{
				if (!st.isStarted())
				{
					return null;
				}
				
				if (st.getInt("games") >= MAX_GAMES)
				{
					htmltext = "30934-05.htm";
				}
				else if (getQuestItemsCount(player, ORB) < 10)
				{
					htmltext = "30934-06.htm";
				}
				else
				{
					// Both sides bet ten orbs, the bet is kept until a hand is shown.
					takeItems(player, ORB, 10);
					st.set("hand", "3");
					htmltext = "30934-07.htm";
				}
				break;
			}
			case "start":
			{
				if (!st.isStarted() || (st.getInt("hand") != 3))
				{
					return null;
				}
				
				// Marsha gives her hand away now and then, every such round counts towards running her out of orbs.
				final int chance = getRandom(100);
				final int hint = getRandom(3);
				final String suffix = String.valueOf((char) ('a' + hint));
				if (chance < 20)
				{
					st.set("games", String.valueOf(st.getInt("games") + 4));
					st.set("hand", String.valueOf(hint));
					htmltext = "30934-08" + suffix + ".htm";
				}
				else if (chance < 50)
				{
					st.set("games", String.valueOf(st.getInt("games") + 4));
					st.set("hand", String.valueOf(getRandomBoolean() ? hint : ((hint + 1) % 3)));
					htmltext = "30934-09" + suffix + ".htm";
				}
				else
				{
					st.set("hand", String.valueOf(getRandom(3)));
					htmltext = "30934-10.htm";
				}
				break;
			}
			case "scissors":
			case "rock":
			case "paper":
			{
				final int hand = st.getInt("hand");
				if (!st.isStarted() || (hand > 2))
				{
					return null;
				}
				
				// Marsha: 0 scissors, 1 rock, 2 paper. A tie returns the bet, a win pays both bets.
				final int choice = "scissors".equals(event) ? 0 : ("rock".equals(event) ? 1 : 2);
				final int page = 11 + choice;
				if (hand == choice)
				{
					giveItems(player, ORB, 10);
				}
				else if (hand == ((choice + 2) % 3))
				{
					giveItems(player, ORB, 20);
				}
				
				st.set("hand", "4");
				htmltext = "30934-" + page + String.valueOf((char) ('a' + hand)) + ".htm";
				break;
			}
			case "flip":
			{
				if (!st.isStarted())
				{
					return null;
				}
				
				if (getQuestItemsCount(player, ORB) < 10)
				{
					htmltext = "30935-03.htm";
					break;
				}
				
				st.set("coin", String.valueOf(getRandom(2)));
				htmltext = "30935-04.htm";
				break;
			}
			case "heads":
			case "tails":
			{
				final int coin = st.getInt("coin");
				if (!st.isStarted() || (coin > 1) || !st.isSet("coin"))
				{
					return null;
				}
				
				if (getQuestItemsCount(player, ORB) < 10)
				{
					htmltext = "30935-03.htm";
					break;
				}
				
				// Heads is 0, tails is 1. Every call needs a new toss.
				st.set("coin", "2");
				final boolean heads = "heads".equals(event);
				if (coin != (heads ? 0 : 1))
				{
					takeItems(player, ORB, 10);
					st.set("streak", "0");
					htmltext = heads ? "30935-06.htm" : "30935-07.htm";
					break;
				}
				
				final int streak = st.getInt("streak");
				final String base = heads ? "30935-05" : "30935-08";
				if (streak >= 4)
				{
					giveItems(player, ORB, 310);
					st.set("streak", "0");
					htmltext = base + "d.htm";
				}
				else
				{
					st.set("streak", String.valueOf(streak + 1));
					htmltext = base + ((streak == 0) ? "" : String.valueOf((char) ('a' + (streak - 1)))) + ".htm";
				}
				break;
			}
			case "collect":
			{
				final int streak = st.getInt("streak");
				if (!st.isStarted() || (streak < 1))
				{
					return null;
				}
				
				final int[] prizes =
				{
					10,
					30,
					70,
					150
				};
				giveItems(player, ORB, prizes[streak - 1]);
				st.set("streak", "0");
				st.set("coin", "2");
				htmltext = "30935-09" + ((streak == 1) ? "" : String.valueOf((char) ('a' + (streak - 2)))) + ".htm";
				break;
			}
			case "again":
			{
				if (!st.isStarted())
				{
					return null;
				}
				
				st.set("streak", "0");
				htmltext = "30935-10.htm";
				break;
			}
			case "30834-09.htm":
			case "30834-09a.htm":
			case "30834-09b.htm":
			case "30834-10.htm":
			case "30834-11a.htm":
			case "30834-06a.htm":
			case "30835-04.htm":
			case "30835-05.htm":
			case "30934-03a.htm":
			case "30935-01.htm":
			case "30935-01a.htm":
			case "30935-01b.htm":
			case "30935-02a.htm":
			{
				if (!st.isStarted())
				{
					return null;
				}
				break;
			}
			default:
			{
				htmltext = null;
				break;
			}
		}
		
		return htmltext;
	}
	
	@Override
	public String onTalk(Npc npc, Player player)
	{
		final QuestState st = getQuestState(player, true);
		String htmltext = getNoQuestMsg(player);
		switch (npc.getId())
		{
			case CEMA:
			{
				if (st.isCreated())
				{
					if (!isWizard(player))
					{
						htmltext = "30834-01.htm";
					}
					else
					{
						htmltext = (player.getLevel() < MIN_LEVEL) ? "30834-02.htm" : "30834-03.htm";
					}
				}
				else if (st.isStarted())
				{
					htmltext = hasQuestItems(player, ORB) ? "30834-07.htm" : "30834-06.htm";
				}
				break;
			}
			case ICARUS:
			{
				if (st.isStarted() && isWizard(player))
				{
					htmltext = "30835-01.htm";
				}
				break;
			}
			case MARSHA:
			{
				if (st.isStarted() && isWizard(player))
				{
					if (st.getInt("games") == 0)
					{
						st.set("games", "1");
						htmltext = "30934-03.htm";
					}
					else
					{
						htmltext = "30934-04.htm";
					}
				}
				break;
			}
			case TRUMPIN:
			{
				if (st.isStarted() && isWizard(player))
				{
					st.set("streak", "0");
					htmltext = "30935-01.htm";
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
	public void onKill(Npc npc, Player player, boolean isPet)
	{
		// Nebulite answers only to wizards, the orb goes to a random party member on the quest.
		final Player member = getRandomPartyMember(player, 1);
		if ((member == null) || !isWizard(member) || getRandomBoolean())
		{
			return;
		}
		
		giveItems(member, ORB, 1);
		playSound(member, QuestSound.ITEMSOUND_QUEST_ITEMGET);
		
		// Now and then Marsha finds new orbs to bet with.
		final QuestState st = getQuestState(member, false);
		final int games = st.getInt("games");
		if ((games > 1) && (getRandom(100) < 10))
		{
			st.set("games", String.valueOf(games - 1));
		}
	}
	
	/**
	 * Gives the reward Lich King Icarus hands out for a bottle of Ectoplasm Liqueur.
	 * @param player the player receiving the reward
	 */
	private void giveIcarusReward(Player player)
	{
		final int chance = getRandom(1000);
		if (chance < 120)
		{
			giveItems(player, 955, 1); // Scroll: Enchant Weapon (Grade D)
		}
		else if (chance < 170)
		{
			giveItems(player, 951, 1); // Scroll: Enchant Weapon (Grade C)
		}
		else if (chance < 330)
		{
			giveItems(player, 2511, getRandom(200) + 401); // Spiritshot: C-grade
		}
		else if (chance < 560)
		{
			giveItems(player, 2510, getRandom(200) + 401); // Spiritshot: D-grade
		}
		else if (chance < 562)
		{
			giveItems(player, 316, 1); // Blood of Saints
		}
		else if (chance < 579)
		{
			giveItems(player, 630, 1); // Square Shield
		}
		else if (chance < 580)
		{
			giveItems(player, 188, 1); // Ghost Staff
		}
		else if (chance < 582)
		{
			giveItems(player, 885, 1); // Ring of Ages
		}
		else if (chance < 583)
		{
			giveItems(player, 103, 1); // Tower Shield
		}
		else if (chance < 585)
		{
			giveItems(player, 917, 1); // Necklace of Mermaid
		}
		else
		{
			giveItems(player, 736, 1); // Scroll of Escape
		}
	}
	
	/**
	 * @param player the player to check
	 * @return {@code true} if the player is a wizard class, the only ones the nebulite answers to
	 */
	private static boolean isWizard(Player player)
	{
		return ArrayUtil.contains(WIZARDS, player.getPlayerClass().getId());
	}
}
