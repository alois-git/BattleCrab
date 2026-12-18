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
package ai.areas.FrozenLabyrinth.IceQueensCastle;

import org.l2jmobius.gameserver.data.xml.DoorData;
import org.l2jmobius.gameserver.data.xml.SkillData;
import org.l2jmobius.gameserver.data.xml.SpawnData;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.instance.Monster;
import org.l2jmobius.gameserver.entity.groups.Party;
import org.l2jmobius.gameserver.entity.spawns.SpawnGroup;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.network.serverpackets.ExShowScreenMessage;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;

/**
 * Ice Queen's Castle, the garden of the Ice Fairy Sirra, following the retail freya_deacon_keeper AI and its makers.<br>
 * A party leader brings every member's 10 Silver Hemocytes to Freya's Steward. Two minutes later the ice barriers close,<br>
 * the garden fills and the party standing by the Steward is sent in. Sirra stays for 34 minutes and 30 seconds.<br>
 * Killing the garden leaders weakens her: the Gardener grants cold resistance, the Servants and Freya's Dog lower her<br>
 * magic and physical defence, and the Captain of the Royal Guard leaves her healers open.
 * @author Mobius
 */
public class IceQueensCastle extends Script
{
	// NPCs
	private static final int STEWARD = 32029;
	private static final int GARDEN_SCULPTURE = 32030;
	private static final int GARDENER = 22100;
	private static final int SERVANT_LEADER = 22102;
	private static final int FREYAS_DOG = 22104;
	private static final int SIRRA = 29056;
	private static final int SIRRAS_PAGE = 29057;
	private static final int ROYAL_GUARD_CAPTAIN = 29060;
	
	// Items
	private static final int SILVER_HEMOCYTE = 8057;
	private static final int PETRIFICATION_SCROLL = 8379;
	
	// Skills
	private static final int RESIST_COLD = 4479;
	private static final int MAGIC_WEAKNESS = 4480;
	private static final int PHYSICAL_WEAKNESS = 4481;
	private static final int PAGE_WEAKNESS = 4482;
	
	// Doors
	private static final int ICE_BARRIER_1 = 23140001;
	private static final int ICE_BARRIER_2 = 23140002;
	
	// Spawn groups
	private static final String[] GARDEN_GROUPS =
	{
		"schuttgart13_mb2314_01m1", // Freya's Gardener and Buffalo
		"schuttgart13_mb2314_02m1", // Freya's Servants
		"schuttgart13_mb2314_03m1", // Freya's Dog and White Bears
		"schuttgart13_mb2314_04m1", // Captain of the Ice Queen's Royal Guard
		"schuttgart13_mb2314_05m1", // Ice Fairy Sirra
	};
	
	// Locations
	private static final Location GARDEN_ENTRANCE = new Location(113533, -126159, -3488);
	private static final Location SCULPTURE_POST = new Location(115792, -125760, -3373);
	
	// Misc
	private static final int HEMOCYTE_COUNT = 10;
	private static final int ENTRY_RADIUS = 1000;
	
	private Npc _steward;
	private Npc _sculpture;
	private Npc _sirra;
	private Player _leader;
	private int _memberCount;
	
	private IceQueensCastle()
	{
		addFirstTalkId(STEWARD);
		addTalkId(STEWARD);
		addSpawnId(GARDEN_SCULPTURE, SIRRA);
		addKillId(GARDENER, SERVANT_LEADER, FREYAS_DOG, ROYAL_GUARD_CAPTAIN, SIRRA);
	}
	
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case "enter":
			{
				return tryEnter(npc, player);
			}
			default:
			{
				if (event.startsWith("32029"))
				{
					return event;
				}
				break;
			}
		}
		
		return null;
	}
	
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case "CLOSE_GATE":
			{
				closeGarden();
				break;
			}
			case "SEND_PARTY":
			{
				sendParty();
				break;
			}
			case "ANNOUNCE_WAIT":
			{
				showToParty("Steward: Please restore the Queen's former appearance!");
				break;
			}
			case "REMAINING_30":
			{
				showToParty("30 minute(s) are remaining.");
				startScriptTimer("REMAINING_20", 600000);
				break;
			}
			case "REMAINING_20":
			{
				showToParty("20 minute(s) are remaining.");
				startScriptTimer("HURRY", 900000);
				break;
			}
			case "HURRY":
			{
				showToParty("Steward: Waste no time!  Please hurry!");
				break;
			}
			case "SIRRA_LEAVES":
			{
				showToParty("Steward: Was it indeed too much to ask...");
				openGarden();
				break;
			}
		}
	}
	
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		_steward = npc;
		if (_leader == null)
		{
			return "32029.html";
		}
		
		final Party party = player.getParty();
		return ((party != null) && (party.getLeaderObjectId() == _leader.getObjectId())) ? "32029-party.html" : "32029-01.html";
	}
	
	@Override
	public void onSpawn(Npc npc)
	{
		if (npc.getId() == SIRRA)
		{
			_sirra = npc;
			startScriptTimer("SIRRA_LEAVES", 2070000);
		}
		else if (npc.getX() > 100000) // The other Garden Sculpture stands in Caron's Dungeon.
		{
			_sculpture = npc;
		}
	}
	
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		switch (npc.getId())
		{
			case GARDENER:
			{
				// The Garden Sculpture lends the party its resistance to the cold of the garden.
				final Party party = (_leader != null) ? _leader.getParty() : null;
				if ((party != null) && (_sculpture != null))
				{
					final Skill skill = SkillData.getInstance().getSkill(RESIST_COLD, 1);
					for (Player member : party.getMembers())
					{
						skill.applyEffects(_sculpture, member);
					}
				}
				break;
			}
			case SERVANT_LEADER:
			{
				weakenSirra(MAGIC_WEAKNESS);
				break;
			}
			case FREYAS_DOG:
			{
				weakenSirra(PHYSICAL_WEAKNESS);
				break;
			}
			case ROYAL_GUARD_CAPTAIN:
			{
				// The mystics guarding Sirra lose the strength the Captain lent them.
				if ((_sirra != null) && _sirra.isMonster())
				{
					final Skill skill = SkillData.getInstance().getSkill(PAGE_WEAKNESS, 1);
					for (Monster minion : _sirra.asMonster().getMinionList().getSpawnedMinions())
					{
						if (minion.getId() == SIRRAS_PAGE)
						{
							skill.applyEffects(_sirra, minion);
						}
					}
				}
				break;
			}
			case SIRRA:
			{
				_sirra = null;
				cancelScriptTimer("SIRRA_LEAVES");
				showToParty("Freya: Heathens! Feel my chill!");
				openGarden();
				break;
			}
			default:
			{
				break;
			}
		}
	}
	
	/**
	 * Handles the party leader's request to enter the garden.
	 * @param npc the Steward
	 * @param player the player asking
	 * @return the html to show, or {@code null}
	 */
	private String tryEnter(Npc npc, Player player)
	{
		_steward = npc;
		if (_leader != null)
		{
			return "32029-01.html";
		}
		
		final Party party = player.getParty();
		if (party == null)
		{
			return "32029-06.html";
		}
		
		if (party.getLeader() != player)
		{
			return "32029-02.html";
		}
		
		for (Player member : party.getMembers())
		{
			if (getQuestItemsCount(member, SILVER_HEMOCYTE) < HEMOCYTE_COUNT)
			{
				final NpcHtmlMessage html = new NpcHtmlMessage(npc.getObjectId());
				html.setHtml(getHtm(player, "32029-03.html").replace("%name%", member.getName()));
				player.sendPacket(html);
				return null;
			}
		}
		
		if ((player.getWeightPenalty() >= 3) || !player.isInventoryUnder80(false))
		{
			player.sendPacket(SystemMessageId.PROGRESS_IN_A_QUEST_IS_POSSIBLE_ONLY_WHEN_YOUR_INVENTORY_S_WEIGHT_AND_VOLUME_ARE_LESS_THAN_80_PERCENT_OF_CAPACITY);
			return null;
		}
		
		for (Player member : party.getMembers())
		{
			takeItems(member, SILVER_HEMOCYTE, HEMOCYTE_COUNT);
		}
		
		giveItems(player, PETRIFICATION_SCROLL, 3);
		_leader = player;
		_memberCount = party.getMemberCount();
		showToParty("Steward: Please wait a moment.", 100000);
		npc.broadcastSay(ChatType.NPC_SHOUT, "Attention please! The gates will be closing shortly. All visitors to the Queen's Castle should leave immediately.");
		startScriptTimer("CLOSE_GATE", 120000);
		return "32029-05.html";
	}
	
	/**
	 * Closes the ice barriers and fills the garden, the retail Close_Door_maker reaction.
	 */
	private void closeGarden()
	{
		if (_sculpture != null)
		{
			_sculpture.teleToLocation(SCULPTURE_POST);
		}
		
		DoorData.getInstance().getDoor(ICE_BARRIER_1).closeMe();
		DoorData.getInstance().getDoor(ICE_BARRIER_2).closeMe();
		for (String name : GARDEN_GROUPS)
		{
			final SpawnGroup group = SpawnData.getInstance().getSpawnGroupByName(name);
			if (group != null)
			{
				group.spawnAll();
			}
		}
		
		startScriptTimer("ANNOUNCE_WAIT", 5000);
		startScriptTimer("SEND_PARTY", 5000);
	}
	
	/**
	 * Sends the party standing by the Steward into the garden, unless members joined after the hemocytes were given.
	 */
	private void sendParty()
	{
		final Party party = (_leader != null) ? _leader.getParty() : null;
		if (party == null)
		{
			return;
		}
		
		if (party.getMemberCount() > _memberCount)
		{
			_steward.broadcastSay(ChatType.NPC_SHOUT, "Are you trying to deceive me?  I'm disappointed.");
			openGarden();
			return;
		}
		
		for (Player member : party.getMembers())
		{
			if (member.isInsideRadius3D(_steward, ENTRY_RADIUS))
			{
				member.teleToLocation(GARDEN_ENTRANCE);
			}
		}
		
		startScriptTimer("REMAINING_30", 300000);
	}
	
	/**
	 * Opens the ice barriers, empties the garden and frees the Steward for the next party.
	 */
	private void openGarden()
	{
		cancelScriptTimer("REMAINING_30");
		cancelScriptTimer("REMAINING_20");
		cancelScriptTimer("HURRY");
		cancelScriptTimer("SIRRA_LEAVES");
		for (String name : GARDEN_GROUPS)
		{
			final SpawnGroup group = SpawnData.getInstance().getSpawnGroupByName(name);
			if (group != null)
			{
				group.despawnAll();
			}
		}
		
		DoorData.getInstance().getDoor(ICE_BARRIER_1).openMe();
		DoorData.getInstance().getDoor(ICE_BARRIER_2).openMe();
		_sirra = null;
		_leader = null;
		_memberCount = 0;
	}
	
	/**
	 * Makes Sirra cast one of her own weaknesses on herself.
	 * @param skillId the weakness skill
	 */
	private void weakenSirra(int skillId)
	{
		if (_sirra != null)
		{
			SkillData.getInstance().getSkill(skillId, 1).applyEffects(_sirra, _sirra);
		}
	}
	
	private void showToParty(String text)
	{
		showToParty(text, 10000);
	}
	
	private void showToParty(String text, int time)
	{
		final Party party = (_leader != null) ? _leader.getParty() : null;
		if (party != null)
		{
			party.broadcastPacket(new ExShowScreenMessage(text, time));
		}
	}
	
	public static void main(String[] args)
	{
		new IceQueensCastle();
	}
}
