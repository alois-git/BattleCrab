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
package ai.others.MonumentOfHeroes;

import org.l2jmobius.gameserver.config.OlympiadConfig;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.olympiad.Hero;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.util.ArrayUtil;

/**
 * Handles the artificial intelligence for the {@code MonumentOfHeroes} NPC.<br>
 * This class manages the behavior and logic associated with this specific monument script.
 * @author Adry_85, Skache
 */
public class MonumentOfHeroes extends Script
{
	// NPCs
	private static final int[] MONUMENTS =
	{
		31690,
		31769,
		31770,
		31771,
		31772
	};
	
	// Items
	private static final int WINGS_OF_DESTINY_CIRCLET = 6842;
	private static final int[] WEAPONS =
	{
		6611, // Infinity Blade
		6612, // Infinity Cleaver
		6613, // Infinity Axe
		6614, // Infinity Rod
		6615, // Infinity Crusher
		6616, // Infinity Scepter
		6617, // Infinity Stinger
		6618, // Infinity Fang
		6619, // Infinity Bow
		6620, // Infinity Wing
		6621, // Infinity Spear
	};
	
	/**
	 * Private constructor for the {@code MonumentOfHeroes} class.<br>
	 * It initializes the NPC IDs if olympiads are enabled in the configuration.
	 */
	private MonumentOfHeroes()
	{
		if (OlympiadConfig.OLYMPIAD_ENABLED)
		{
			addStartNpc(MONUMENTS);
			addTalkId(MONUMENTS);
		}
	}
	
	/**
	 * Handles various events for the Monument of Heroes script.<br>
	 * It processes rewards, hero lists, and item distribution based on player status.
	 * @param event The name of the event to trigger.
	 * @param npc The {@code Npc} instance involved in the interaction.
	 * @param player The {@code Player} interacting with the monument.
	 * @return A {@code String} containing HTML text or {@code null}.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case "HeroClaim":
			{
				final int objectId = player.getObjectId();
				if (Hero.getInstance().isHero(objectId))
				{
					return "already_hero_status.htm";
				}
				else if (!Hero.getInstance().isUnclaimedHero(objectId) || player.isSubClassActive() || (player.getLevel() < 76))
				{
					return "no_hero_status.htm";
				}
				else
				{
					return "receive_hero.htm";
				}
			}
			case "HeroReceive":
			{
				Hero.getInstance().claimHero(player);
				return null;
			}
			case "HeroWeapon":
			{
				if (player.isHero())
				{
					return hasAtLeastOneQuestItem(player, WEAPONS) ? "already_have_weapon.htm" : "weapon_list.htm";
				}
				
				return "not_a_hero.htm";
			}
			case "HeroCirclet":
			{
				if (player.isHero())
				{
					if (!hasQuestItems(player, WINGS_OF_DESTINY_CIRCLET))
					{
						giveItems(player, WINGS_OF_DESTINY_CIRCLET, 1);
					}
					else
					{
						return "already_have_circlet.htm";
					}
				}
				else
				{
					return "not_a_hero.htm";
				}
				break;
			}
			default:
			{
				final int weaponId = Integer.parseInt(event);
				if (player.isHero() && ArrayUtil.contains(WEAPONS, weaponId) && !hasAtLeastOneQuestItem(player, WEAPONS))
				{
					giveItems(player, weaponId, 1);
				}
				break;
			}
		}
		
		return null;
	}
	
	/**
	 * This is the entry point for the {@code MonumentOfHeroes} class.<br>
	 * It initializes a new instance of the script to start the logic.
	 * @param args The command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new MonumentOfHeroes();
	}
}
