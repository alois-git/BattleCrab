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
package ai.areas.PrimevalIsle.Vervato;

import org.l2jmobius.gameserver.data.xml.MapRegionData;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.groups.Party;
import org.l2jmobius.gameserver.entity.itemcontainer.Inventory;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;

/**
 * Vervato, the corpse summoner of the Primeval Isle wharf.<br>
 * For a fee he casts Corpse Revival and, once the cast ends, pulls the bodies of the payer's dead party members on the island to his feet.<br>
 * The bodies stay dead, the party still has to revive them.
 * @author Skache
 */
public class Vervato extends Script
{
	// NPC
	private static final int VERVATO = 32104;
	
	// Skill
	private static final SkillHolder CORPSE_REVIVAL = new SkillHolder(5121, 1); // Production - Corpse Revival
	
	// Misc
	private static final int FEE = 200000;
	private static final Location CORPSE_LOCATION = new Location(11320, -23504, -3640);
	private static final int DONE_PAGE_DELAY = 3000;
	
	private Vervato()
	{
		addStartNpc(VERVATO);
		addFirstTalkId(VERVATO);
		addTalkId(VERVATO);
	}
	
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case "SUMMON":
			{
				if ((npc == null) || (player == null))
				{
					return null;
				}
				
				if (!hasCorpse(npc, player))
				{
					return "32104-02.html";
				}
				
				// One summoning at a time, the script value holds the payer until the result page is shown.
				if (!npc.isScriptValue(0))
				{
					return "32104-05.html";
				}
				
				if (player.getAdena() < FEE)
				{
					return "32104-03.html";
				}
				
				takeItems(player, Inventory.ADENA_ID, FEE);
				npc.setScriptValue(player.getObjectId());
				final Skill skill = CORPSE_REVIVAL.getSkill();
				npc.setTarget(npc);
				npc.doCast(skill);
				
				// The bodies move when the cast ends.
				startScriptTimer("CORPSES", skill.getHitTime(), npc);
				break;
			}
			default:
			{
				break;
			}
		}
		
		return null;
	}
	
	/**
	 * Handles the corpse summoning steps of Vervato and the result page shown afterwards.
	 * @param event The name of the event to trigger.
	 * @param npc The {@code Npc} instance involved in the event.
	 * @param player The {@code Player} instance interacting with the NPC.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case "CORPSES":
			{
				final Player payer = World.getPlayer(npc.getScriptValue());
				if (payer != null)
				{
					final Party party = payer.getParty();
					if (party != null)
					{
						for (Player member : party.getMembers())
						{
							if (isCorpse(npc, member))
							{
								member.teleToLocation(CORPSE_LOCATION);
							}
						}
					}
				}
				
				startScriptTimer("DONE", DONE_PAGE_DELAY, npc);
				break;
			}
			case "DONE":
			{
				final Player payer = World.getPlayer(npc.getScriptValue());
				npc.setScriptValue(0);
				if (payer != null)
				{
					showHtmlFile(payer, "32104-04.html", npc);
				}
				break;
			}
			default:
			{
				break;
			}
		}
	}
	
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		return "32104.html";
	}
	
	/**
	 * @param npc Vervato
	 * @param player the player asking for the summon
	 * @return {@code true} if the player's party has a body Vervato can reach
	 */
	private boolean hasCorpse(Npc npc, Player player)
	{
		final Party party = player.getParty();
		if (party == null)
		{
			return false;
		}
		
		for (Player member : party.getMembers())
		{
			if (isCorpse(npc, member))
			{
				return true;
			}
		}
		
		return false;
	}
	
	/**
	 * Retail reaches the bodies inside Vervato's territory, the whole 20_17 map, which is the Primeval Isle map region.
	 * @param npc Vervato
	 * @param member the party member to check
	 * @return {@code true} if the member is a body Vervato can summon
	 */
	private boolean isCorpse(Npc npc, Player member)
	{
		return (member != null) && member.isDead() && member.isOnline() && (member.getInstanceId() == 0) && (MapRegionData.getInstance().getMapRegion(member) == MapRegionData.getInstance().getMapRegion(npc));
	}
	
	public static void main(String[] args)
	{
		new Vervato();
	}
}
