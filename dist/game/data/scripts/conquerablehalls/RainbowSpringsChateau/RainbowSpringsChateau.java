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
package conquerablehalls.RainbowSpringsChateau;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.time.Instant;
import java.time.ZoneId;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.Future;

import org.l2jmobius.commons.database.DatabaseFactory;
import org.l2jmobius.commons.threads.ThreadPool;
import org.l2jmobius.commons.util.Rnd;
import org.l2jmobius.gameserver.config.ConquerableHallSiegeConfig;
import org.l2jmobius.gameserver.data.sql.ClanHallTable;
import org.l2jmobius.gameserver.data.sql.ClanTable;
import org.l2jmobius.gameserver.data.xml.MapRegionData;
import org.l2jmobius.gameserver.data.xml.SkillData;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.enums.player.TeleportWhereType;
import org.l2jmobius.gameserver.entity.clan.Clan;
import org.l2jmobius.gameserver.entity.groups.Party;
import org.l2jmobius.gameserver.entity.item.enums.ItemProcessType;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.siege.SiegeClan;
import org.l2jmobius.gameserver.mechanics.siege.SiegeClanType;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.ClanHallSiegeEngine;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.SiegeStatus;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.network.serverpackets.ExShowScreenMessage;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;
import org.l2jmobius.gameserver.network.serverpackets.SystemMessage;
import org.l2jmobius.gameserver.util.ArrayUtil;
import org.l2jmobius.gameserver.util.LocationUtil;

/**
 * This class handles the siege mechanics for the {@code RainbowSpringsChateau} conquerable hall.<br>
 * It manages the specific logic, rewards, and events associated with this location.
 * @author LordWinter, Mobius
 */
public class RainbowSpringsChateau extends ClanHallSiegeEngine
{
	private static final DateTimeFormatter SIMPLE_FORMAT = DateTimeFormatter.ofPattern("HH:mm dd.MM.yyyy");
	
	private static final int WAR_DECREES = 8034;
	private static final int RAINBOW_NECTAR = 8030;
	private static final int RAINBOW_MWATER = 8031;
	private static final int RAINBOW_WATER = 8032;
	private static final int RAINBOW_SULFUR = 8033;
	
	private static final int MESSENGER = 35604;
	private static final int CARETAKER = 35603;
	private static final int CHEST = 35593; // Mimic.
	private static final int CHEST_MIMIC_B = 35594;
	private static final int TREASURE_BOX = 35595;
	private static final int SWEEPER_YETI = 35600;
	private static final int TREASURE_BOXES_PER_ARENA = 10;
	private static final int ENRAGED_YETI = 35592;
	
	protected static final Map<Integer, Integer> _warDecreesCount = new HashMap<>();
	protected static final List<Clan> _acceptedClans = new ArrayList<>();
	protected static ArrayList<Integer> _playersOnArena = new ArrayList<>();
	protected static final Set<Npc> chests = ConcurrentHashMap.newKeySet(); // The refill task iterates while kills remove.
	
	private static final int ITEM_A = 8035;
	private static final int ITEM_B = 8036;
	private static final int ITEM_C = 8037;
	private static final int ITEM_D = 8038;
	private static final int ITEM_E = 8039;
	private static final int ITEM_F = 8040;
	private static final int ITEM_G = 8041;
	private static final int ITEM_H = 8042;
	private static final int ITEM_I = 8043;
	private static final int ITEM_K = 8045;
	private static final int ITEM_L = 8046;
	private static final int ITEM_N = 8047;
	private static final int ITEM_O = 8048;
	private static final int ITEM_P = 8049;
	private static final int ITEM_R = 8050;
	private static final int ITEM_S = 8051;
	private static final int ITEM_T = 8052;
	private static final int ITEM_U = 8053;
	private static final int ITEM_W = 8054;
	private static final int ITEM_Y = 8055;
	
	protected static int _generated;
	protected Future<?> _task = null;
	protected Future<?> _chesttask = null;
	private Clan _winner;
	
	private static class Word
	{
		private final String _name;
		private final int[][] _items;
		
		public Word(String name, int[]... items)
		{
			_name = name;
			_items = items;
		}
		
		public String getName()
		{
			return _name;
		}
		
		public int[][] getItems()
		{
			return _items;
		}
	}
	
	private static final int[] GOURDS =
	{
		35588,
		35589,
		35590,
		35591
	};
	
	private static Npc[] _gourds = new Npc[4];
	private static Npc[] _yetis = new Npc[4];
	protected Npc _chest1;
	protected Npc _chest2;
	protected Npc _chest3;
	protected Npc _chest4;
	
	private static final Skill[] DEBUFFS =
	{
		SkillData.getInstance().getSkill(4991, 1)
	};
	
	private static final int[] YETIS =
	{
		35596,
		35597,
		35598,
		35599
	};
	
	private static final int[][] ARENAS =
	{
		// @formatter:off
		{151562, -127080, -2214},
		{153141, -125335, -2214},
		{153892, -127530, -2214},
		{155657, -125752, -2214},
	};
	
	private static final int[][] YETIS_SPAWN =
	{
		{151560, -127075, -2221},
		{153129, -125337, -2221},
		{153884, -127534, -2221},
		{156657, -125753, -2221},
	};
	
	protected static final int[][] CHESTS_SPAWN =
	{
		{151560, -127075, -2221},
		{153129, -125337, -2221},
		{153884, -127534, -2221},
		{155657, -125753, -2221},
		
	};
	
	// One sweeper yeti stands in every arena.
	private static final int[][] SWEEPER_YETIS_SPAWN =
	{
		{151556, -127202, -2208, 16384},
		{153136, -125219, -2208, 16384},
		{153887, -127654, -2208, 16384},
		{155658, -125638, -2208, 16384}
	};
	
	protected static final Word[] WORLD_LIST =
	{
		new Word("BABYDUCK", new int[] {ITEM_B, 2}, new int[] {ITEM_A, 1}, new int[] {ITEM_Y, 1}, new int[] {ITEM_D, 1}, new int[] {ITEM_U, 1}, new int[] {ITEM_C, 1}, new int[] {ITEM_K, 1}),
		new Word("ALBATROS", new int[] {ITEM_A, 2}, new int[] {ITEM_L, 1}, new int[] {ITEM_B, 1}, new int[] {ITEM_T, 1}, new int[] {ITEM_R, 1}, new int[] {ITEM_O, 1}, new int[] {ITEM_S, 1}),
		new Word("PELICAN", new int[] {ITEM_P, 1}, new int[] {ITEM_E, 1}, new int[] {ITEM_L, 1}, new int[] {ITEM_I, 1}, new int[] {ITEM_C, 1}, new int[] {ITEM_A, 1}, new int[] {ITEM_N, 1}),
		new Word("KINGFISHER", new int[] {ITEM_K, 1}, new int[] {ITEM_I, 1}, new int[] {ITEM_N, 1}, new int[] {ITEM_G, 1}, new int[] {ITEM_F, 1}, new int[] {ITEM_I, 1}, new int[] {ITEM_S, 1}, new int[] {ITEM_H, 1}, new int[] {ITEM_E, 1}, new int[] {ITEM_R, 1}),
		new Word("CYGNUS", new int[] {ITEM_C, 1}, new int[] {ITEM_Y, 1}, new int[] {ITEM_G, 1}, new int[] {ITEM_N, 1}, new int[] {ITEM_U, 1}, new int[] {ITEM_S, 1}),
		new Word("TRITON", new int[] {ITEM_T, 2}, new int[] {ITEM_R, 1}, new int[] {ITEM_I, 1}, new int[] {ITEM_N, 1}),
		new Word("RAINBOW", new int[] {ITEM_R, 1}, new int[] {ITEM_A, 1}, new int[] {ITEM_I, 1}, new int[] {ITEM_N, 1}, new int[] {ITEM_B, 1}, new int[] {ITEM_O, 1}, new int[] {ITEM_W, 1}),
		new Word("SPRING", new int[] {ITEM_S, 1}, new int[] {ITEM_P, 1}, new int[] {ITEM_R, 1}, new int[] {ITEM_I, 1}, new int[] {ITEM_N, 1}, new int[] {ITEM_G, 1})
		// @formatter:on
	};
	
	/**
	 * Initializes the {@code RainbowSpringsChateau} instance.<br>
	 * This constructor registers all necessary NPCs and interaction IDs.<br>
	 * It also sets up spawn and kill events for various entities like gourds and yetis.
	 */
	public RainbowSpringsChateau()
	{
		super(RAINBOW_SPRINGS);
		
		addFirstTalkId(MESSENGER);
		addFirstTalkId(CARETAKER);
		addFirstTalkId(YETIS);
		addTalkId(MESSENGER);
		addTalkId(CARETAKER);
		addTalkId(YETIS);
		
		for (int squashes : GOURDS)
		{
			addSpawnId(squashes);
			addKillId(squashes);
		}
		
		addSpawnId(ENRAGED_YETI);
		
		addSkillSeeId(YETIS);
		
		addKillId(CHEST, CHEST_MIMIC_B, TREASURE_BOX);
		
		_generated = -1;
		_winner = ClanTable.getInstance().getClan(_hall.getOwnerId());
	}
	
	/**
	 * Handles specific interactions between a {@code Player} and an {@code Npc}.<br>
	 * It processes events like registration, cancellation, and arena teleportation.<br>
	 * The method also checks for required items to grant rewards based on the current state.
	 * @param event The name of the action being performed by the player.
	 * @param npc The {@code Npc} entity interacting with the player.
	 * @param player The {@code Player} performing the action.
	 * @return A string containing the HTML response to display to the player, or {@code null}.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		String htmltext = event;
		final Clan clan = player.getClan();
		
		switch (npc.getId())
		{
			case MESSENGER:
			{
				switch (event)
				{
					case "Register":
					{
						if (!player.isClanLeader())
						{
							htmltext = "35604-07.htm";
						}
						else if ((clan.getCastleId() > 0) || (clan.getHideoutId() > 0))
						{
							htmltext = "35604-09.htm";
						}
						else if (!_hall.isRegistering())
						{
							htmltext = "35604-11.htm";
						}
						else if (_warDecreesCount.containsKey(clan.getId()))
						{
							htmltext = "35604-10.htm";
						}
						else if (getAttackers().size() >= 4)
						{
							htmltext = "35604-18.htm";
						}
						else if ((clan.getLevel() < 3) || (clan.getMembersCount() < 5))
						{
							htmltext = "35604-08.htm";
						}
						else
						{
							final Item warDecrees = player.getInventory().getItemByItemId(WAR_DECREES);
							if (warDecrees == null)
							{
								htmltext = "35604-05.htm";
							}
							else
							{
								final int count = warDecrees.getCount();
								_warDecreesCount.put(clan.getId(), count);
								player.destroyItem(ItemProcessType.DESTROY, warDecrees, npc, true);
								registerClan(clan, count, true);
								htmltext = "35604-06.htm";
							}
						}
						break;
					}
					case "Cancel":
					{
						if (!player.isClanLeader())
						{
							htmltext = "35604-08.htm";
						}
						else if (!_warDecreesCount.containsKey(clan.getId()))
						{
							htmltext = "35604-12.htm";
						}
						else if (!_hall.isRegistering())
						{
							htmltext = "35604-13.htm";
						}
						else
						{
							registerClan(clan, 0, false);
							htmltext = "35604-17.htm";
						}
						break;
					}
					case "Unregister":
					{
						if (!player.isClanLeader())
						{
							htmltext = "35604-07.htm";
						}
						else if (_hall.isRegistering())
						{
							if (_warDecreesCount.containsKey(clan.getId()))
							{
								player.addItem(ItemProcessType.REFUND, WAR_DECREES, _warDecreesCount.get(clan.getId()) / 2, npc, true);
								_warDecreesCount.remove(clan.getId());
								htmltext = "35604-14.htm";
							}
							else
							{
								htmltext = "35604-16.htm";
							}
						}
						else if (_hall.isWaitingBattle())
						{
							_acceptedClans.remove(clan);
							htmltext = "35604-16.htm";
						}
						break;
					}
				}
				break;
			}
			case CARETAKER:
			{
				switch (event)
				{
					case "GoToArena":
					{
						final Party party = player.getParty();
						if (clan == null)
						{
							htmltext = "35603-07.htm";
						}
						else if (!player.isClanLeader())
						{
							htmltext = "35603-02.htm";
						}
						else if (!player.isInParty())
						{
							htmltext = "35603-03.htm";
						}
						else if (party.getLeaderObjectId() != player.getObjectId())
						{
							htmltext = "35603-04.htm";
						}
						else
						{
							final int clanId = player.getClanId();
							boolean nonClanMemberInParty = false;
							for (Player member : party.getMembers())
							{
								if (member.getClanId() != clanId)
								{
									nonClanMemberInParty = true;
									break;
								}
							}
							
							if (nonClanMemberInParty)
							{
								htmltext = "35603-05.htm";
							}
							else if (party.getMemberCount() < 5)
							{
								htmltext = "35603-06.htm";
							}
							else if ((clan.getCastleId() > 0) || ((clan.getHideoutId() > 0) && (clan.getHideoutId() != _hall.getId())))
							{
								htmltext = "35603-08.htm";
							}
							else if (clan.getLevel() < ConquerableHallSiegeConfig.CHS_CLAN_MINLEVEL)
							{
								htmltext = "35603-09.htm";
							}
							else if (!_acceptedClans.contains(clan))
							{
								htmltext = "35603-10.htm";
							}
							else
							{
								portToArena(player, _acceptedClans.indexOf(clan));
								return null;
							}
						}
						break;
					}
				}
				break;
			}
		}
		
		if (event.startsWith("getItem"))
		{
			final NpcHtmlMessage html = new NpcHtmlMessage(npc.getObjectId());
			boolean has = true;
			if (_generated == -1)
			{
				has = false;
			}
			else
			{
				final Word word = WORLD_LIST[_generated];
				switch (_generated)
				{
					case 0:
					{
						has = (player.getInventory().getInventoryItemCount(ITEM_B, -1) >= 2) && (player.getInventory().getInventoryItemCount(ITEM_A, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_Y, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_D, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_U, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_C, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_K, -1) >= 1);
						break;
					}
					case 1:
					{
						has = (player.getInventory().getInventoryItemCount(ITEM_A, -1) >= 2) && (player.getInventory().getInventoryItemCount(ITEM_L, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_B, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_T, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_R, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_O, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_S, -1) >= 1);
						break;
					}
					case 2:
					{
						has = (player.getInventory().getInventoryItemCount(ITEM_P, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_E, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_L, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_I, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_C, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_A, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_N, -1) >= 1);
						break;
					}
					case 3:
					{
						has = (player.getInventory().getInventoryItemCount(ITEM_K, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_I, -1) >= 2) && (player.getInventory().getInventoryItemCount(ITEM_N, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_G, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_F, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_S, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_H, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_E, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_R, -1) >= 1);
						break;
					}
					case 4:
					{
						has = (player.getInventory().getInventoryItemCount(ITEM_C, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_Y, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_G, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_N, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_U, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_S, -1) >= 1);
						break;
					}
					case 5:
					{
						has = (player.getInventory().getInventoryItemCount(ITEM_T, -1) >= 2) && (player.getInventory().getInventoryItemCount(ITEM_R, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_I, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_O, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_N, -1) >= 1);
						break;
					}
					case 6:
					{
						has = (player.getInventory().getInventoryItemCount(ITEM_R, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_A, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_I, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_N, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_B, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_O, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_W, -1) >= 1);
						break;
					}
					case 7:
					{
						has = (player.getInventory().getInventoryItemCount(ITEM_S, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_P, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_R, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_I, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_N, -1) >= 1) && (player.getInventory().getInventoryItemCount(ITEM_G, -1) >= 1);
						break;
					}
				}
				
				if (has)
				{
					for (int[] itemInfo : word.getItems())
					{
						player.destroyItemByItemId(ItemProcessType.DESTROY, itemInfo[0], itemInfo[1], player, true);
					}
					
					final int rnd = Rnd.get(100);
					if ((_generated >= 0) && (_generated <= 5))
					{
						if (rnd < 70)
						{
							giveItems(player, RAINBOW_NECTAR, 1);
						}
						else if (rnd < 80)
						{
							giveItems(player, RAINBOW_MWATER, 1);
						}
						else if (rnd < 90)
						{
							giveItems(player, RAINBOW_WATER, 1);
						}
						else
						{
							giveItems(player, RAINBOW_SULFUR, 1);
						}
					}
					else
					{
						if (rnd < 10)
						{
							giveItems(player, RAINBOW_NECTAR, 1);
						}
						else if (rnd < 40)
						{
							giveItems(player, RAINBOW_MWATER, 1);
						}
						else if (rnd < 70)
						{
							giveItems(player, RAINBOW_WATER, 1);
						}
						else
						{
							giveItems(player, RAINBOW_SULFUR, 1);
						}
					}
				}
				
				if (!has)
				{
					html.setFile(player, "data/scripts/conquerablehalls/RainbowSpringsChateau/35596-02.htm");
				}
				else
				{
					html.setFile(player, "data/scripts/conquerablehalls/RainbowSpringsChateau/35596-04.htm");
				}
				
				player.sendPacket(html);
			}
			
			return null;
		}
		else if (event.startsWith("seeItem"))
		{
			final NpcHtmlMessage html = new NpcHtmlMessage(npc.getObjectId());
			html.setFile(player, "data/scripts/conquerablehalls/RainbowSpringsChateau/35596-05.htm");
			if (_generated == -1)
			{
				html.replace("%word%", "Undecided");
			}
			else
			{
				html.replace("%word%", WORLD_LIST[_generated].getName());
			}
			
			player.sendPacket(html);
			return null;
		}
		
		return htmltext;
	}
	
	/**
	 * Handles the initial interaction between a {@code Player} and an {@code Npc}.<br>
	 * It determines which HTML message to send based on the specific NPC ID.<br>
	 * The method updates the player's last quest NPC object before returning.
	 * @param npc The {@code Npc} that the player is talking to.
	 * @param player The {@code Player} who initiated the conversation.
	 * @return An empty {@code String} as the message is sent via packets.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		final NpcHtmlMessage html = new NpcHtmlMessage(npc.getObjectId());
		final int npcId = npc.getId();
		
		if (npcId == MESSENGER)
		{
			final int hallOwnerId = _hall.getOwnerId();
			final String main = (hallOwnerId > 0) ? "35604-01.htm" : "35604-00.htm";
			html.setFile(player, "data/scripts/conquerablehalls/RainbowSpringsChateau/" + main);
			html.replace("%nextSiege%", Instant.ofEpochMilli(_hall.getSiegeDate().getTimeInMillis()).atZone(ZoneId.systemDefault()).format(SIMPLE_FORMAT));
			if (hallOwnerId > 0)
			{
				html.replace("%owner%", ClanTable.getInstance().getClan(_hall.getOwnerId()).getName());
			}
			
			player.sendPacket(html);
		}
		else if (npcId == CARETAKER)
		{
			final String main = (_hall.isInSiege() || !_hall.isWaitingBattle()) ? "35603-00.htm" : "35603-01.htm";
			html.setFile(player, "data/scripts/conquerablehalls/RainbowSpringsChateau/" + main);
			player.sendPacket(html);
		}
		else if (ArrayUtil.contains(YETIS, npcId))
		{
			final Clan clan = player.getClan();
			if (_acceptedClans.contains(clan))
			{
				final int index = _acceptedClans.indexOf(clan);
				if (npcId == YETIS[index])
				{
					html.setFile(player, "data/scripts/conquerablehalls/RainbowSpringsChateau/35596-01.htm");
				}
				else
				{
					html.setFile(player, "data/scripts/conquerablehalls/RainbowSpringsChateau/35596-06.htm");
				}
			}
			else
			{
				html.setFile(player, "data/scripts/conquerablehalls/RainbowSpringsChateau/35596-06.htm");
			}
			
			player.sendPacket(html);
		}
		
		player.setLastQuestNpcObject(npc.getObjectId());
		return "";
	}
	
	/**
	 * Handles special logic when a player uses specific skills on an {@code Npc}.<br>
	 * This method checks if the caster belongs to an accepted clan and triggers unique effects.<br>
	 * Effects include spawning enemies, modifying gourd health, moving gourds, or casting debuffs.
	 * @param npc The {@code Npc} being targeted by the skill.
	 * @param caster The {@code Player} who cast the skill.
	 * @param skill The {@code Skill} object used for the action.
	 * @param targets A list of {@code WorldObject} entities affected by the skill.
	 * @param isSummon A boolean indicating if the skill is a summon.
	 */
	@Override
	public void onSkillSee(Npc npc, Player caster, Skill skill, List<WorldObject> targets, boolean isSummon)
	{
		if (targets.contains(npc))
		{
			final Clan clan = caster.getClan();
			if ((clan == null) || !_acceptedClans.contains(clan))
			{
				return;
			}
			
			final int index = _acceptedClans.indexOf(clan);
			int warIndex = Integer.MIN_VALUE;
			
			if (npc.isInsideRadius2D(caster, 60))
			{
				switch (skill.getId())
				{
					case 2240:
					{
						if (getRandom(100) < 10)
						{
							addSpawn(ENRAGED_YETI, caster.getX() + 10, caster.getY() + 10, caster.getZ(), 0, false, 0, false);
						}
						
						reduceGourdHp(index, caster);
						break;
					}
					case 2241:
					{
						warIndex = rndEx(_acceptedClans.size(), index);
						if (warIndex == Integer.MIN_VALUE)
						{
							return;
						}
						
						increaseGourdHp(warIndex);
						break;
					}
					case 2242:
					{
						warIndex = rndEx(_acceptedClans.size(), index);
						if (warIndex == Integer.MIN_VALUE)
						{
							return;
						}
						
						moveGourds(warIndex);
						break;
					}
					case 2243:
					{
						warIndex = rndEx(_acceptedClans.size(), index);
						if (warIndex == Integer.MIN_VALUE)
						{
							return;
						}
						
						castDebuffsOnEnemies(caster, warIndex);
						break;
					}
				}
			}
		}
	}
	
	/**
	 * Handles the logic when an {@code Npc} is killed by a {@code Player}.<br>
	 * It checks if the killer belongs to an accepted clan.<br>
	 * If a chest is destroyed, it handles loot drops based on random chances.<br>
	 * If a gourd is destroyed, it marks the mission as complete and ends the siege.
	 * @param npc The {@code Npc} that was killed.
	 * @param killer The {@code Player} who performed the kill.
	 * @param isSummon Indicates if the kill was caused by a summon.
	 */
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		final Clan clan = killer.getClan();
		if ((clan == null) || !_acceptedClans.contains(clan))
		{
			return;
		}
		
		final int index = _acceptedClans.indexOf(clan);
		
		final int npcId = npc.getId();
		if ((npcId == CHEST) || (npcId == CHEST_MIMIC_B) || (npcId == TREASURE_BOX))
		{
			chests.remove(npc);
			
			final int chance = Rnd.get(100);
			if (chance <= 5)
			{
				npc.dropItem(killer, ITEM_A, 1);
			}
			else if ((chance > 5) && (chance <= 10))
			{
				npc.dropItem(killer, ITEM_B, 1);
			}
			else if ((chance > 10) && (chance <= 15))
			{
				npc.dropItem(killer, ITEM_C, 1);
			}
			else if ((chance > 15) && (chance <= 20))
			{
				npc.dropItem(killer, ITEM_D, 1);
			}
			else if ((chance > 20) && (chance <= 25))
			{
				npc.dropItem(killer, ITEM_E, 1);
			}
			else if ((chance > 25) && (chance <= 30))
			{
				npc.dropItem(killer, ITEM_F, 1);
			}
			else if ((chance > 30) && (chance <= 35))
			{
				npc.dropItem(killer, ITEM_G, 1);
			}
			else if ((chance > 35) && (chance <= 40))
			{
				npc.dropItem(killer, ITEM_H, 1);
			}
			else if ((chance > 40) && (chance <= 45))
			{
				npc.dropItem(killer, ITEM_I, 1);
			}
			else if ((chance > 45) && (chance <= 50))
			{
				npc.dropItem(killer, ITEM_K, 1);
			}
			else if ((chance > 50) && (chance <= 55))
			{
				npc.dropItem(killer, ITEM_L, 1);
			}
			else if ((chance > 55) && (chance <= 60))
			{
				npc.dropItem(killer, ITEM_N, 1);
			}
			else if ((chance > 60) && (chance <= 65))
			{
				npc.dropItem(killer, ITEM_O, 1);
			}
			else if ((chance > 65) && (chance <= 70))
			{
				npc.dropItem(killer, ITEM_P, 1);
			}
			else if ((chance > 70) && (chance <= 75))
			{
				npc.dropItem(killer, ITEM_R, 1);
			}
			else if ((chance > 75) && (chance <= 80))
			{
				npc.dropItem(killer, ITEM_S, 1);
			}
			else if ((chance > 80) && (chance <= 85))
			{
				npc.dropItem(killer, ITEM_T, 1);
			}
			else if ((chance > 85) && (chance <= 90))
			{
				npc.dropItem(killer, ITEM_U, 1);
			}
			else if ((chance > 90) && (chance <= 95))
			{
				npc.dropItem(killer, ITEM_W, 1);
			}
			else if (chance > 95)
			{
				npc.dropItem(killer, ITEM_Y, 1);
			}
		}
		
		if (npcId == GOURDS[index])
		{
			_missionAccomplished = true;
			_winner = ClanTable.getInstance().getClan(clan.getId());
			
			synchronized (this)
			{
				cancelSiegeTask();
				finishGame();
			}
		}
	}
	
	/**
	 * This method is called when an {@code Npc} spawns.<br>
	 * It handles specific behaviors for different NPC types.<br>
	 * For example, it triggers a shout for the {@code ENRAGED_YETI}.<br>
	 * It also disables AI and immobilizes certain gourd NPCs.
	 * @param npc The {@code Npc} instance that was just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		final int npcId = npc.getId();
		if (npcId == ENRAGED_YETI)
		{
			npc.broadcastSay(ChatType.NPC_SHOUT, "Oooh! Who poured nectar on my head while I was sleeping?");
		}
		
		if (ArrayUtil.contains(GOURDS, npcId))
		{
			npc.disableCoreAI(true);
			npc.setImmobilized(true);
		}
	}
	
	/**
	 * Starts the siege event for the hall.<br>
	 * This method checks if there are at least 2 accepted clans to begin.<br>
	 * If not enough clans join, it cancels the siege and notifies all players.<br>
	 * Otherwise, it spawns the required gourds and yetis.
	 */
	@Override
	public void startSiege()
	{
		if ((_acceptedClans == null) || _acceptedClans.isEmpty() || (_acceptedClans.size() < 2))
		{
			onSiegeEnds();
			_acceptedClans.clear();
			_hall.updateNextSiege();
			final SystemMessage sm = new SystemMessage(SystemMessageId.THE_SIEGE_OF_S1_HAS_BEEN_CANCELED_DUE_TO_LACK_OF_INTEREST);
			sm.addString(ClanHallTable.getInstance().getClanHallById(_hall.getId()).getName());
			World.broadcastToAllOnlinePlayers(sm);
			return;
		}
		
		spawnGourds();
		spawnYetis();
		
		// The game is played for 58 minutes and ends in a draw when no gourd is destroyed.
		_siegeTask = ThreadPool.schedule(this::finishGame, 3480000);
	}
	
	/**
	 * Ends the game and sends the players in the arenas back to town after the 2 minutes of end time.
	 */
	private void finishGame()
	{
		endSiege();
		
		ThreadPool.schedule(() ->
		{
			for (int id : _playersOnArena)
			{
				final Player pl = World.getPlayer(id);
				if (pl != null)
				{
					pl.teleToLocation(TeleportWhereType.TOWN);
				}
			}
			
			_playersOnArena = new ArrayList<>();
		}, 120 * 1000);
	}
	
	/**
	 * Prepares the hall for a new siege event.<br>
	 * It registers the current owner and banishes all foreigners.<br>
	 * A system message is broadcast to all online players.<br>
	 * The siege status is updated and a task is scheduled to start the battle.
	 */
	@Override
	public void prepareOwner()
	{
		if (_hall.getOwnerId() > 0)
		{
			registerClan(ClanTable.getInstance().getClan(_hall.getOwnerId()), 10000, true);
		}
		
		selectClans();
		_hall.banishForeigners();
		final SystemMessage msg = new SystemMessage(SystemMessageId.THE_REGISTRATION_TERM_FOR_S1_HAS_ENDED);
		msg.addString(ClanHallTable.getInstance().getClanHallById(_hall.getId()).getName());
		World.broadcastToAllOnlinePlayers(msg);
		_hall.updateSiegeStatus(SiegeStatus.WAITING_BATTLE);
		_siegeTask = ThreadPool.schedule(new SiegeStarts(), 3600000);
	}
	
	/**
	 * Ends the current siege event.<br>
	 * This method clears the hall ownership and releases resources.<br>
	 * It also calls the superclass {@code endSiege()} method.
	 */
	@Override
	public void endSiege()
	{
		final int ownerId = _hall.getOwnerId();
		if (ownerId > 0)
		{
			final Clan clan = ClanTable.getInstance().getClan(ownerId);
			clan.setHideoutId(0);
			_hall.free();
		}
		
		super.endSiege();
	}
	
	/**
	 * This method is called when a siege event finishes.<br>
	 * It cleans up the map by removing all active entities.<br>
	 * It also clears any temporary data tables used during the siege.
	 */
	@Override
	public void onSiegeEnds()
	{
		unSpawnGourds();
		unSpawnYetis();
		unSpawnChests();
		clearTables();
	}
	
	/**
	 * Teleports the leader and their party members to a specific arena.<br>
	 * This method validates the arena ID before moving players.<br>
	 * It also removes active effects and summons from all party members during teleportation.
	 * @param leader The {@code Player} who is leading the group.
	 * @param arena The index of the destination arena.
	 */
	protected void portToArena(Player leader, int arena)
	{
		if ((arena < 0) || (arena > 3))
		{
			LOGGER.warning(getClass().getSimpleName() + ": Wrong arena id passed: " + arena);
			return;
		}
		
		for (Player pc : leader.getParty().getMembers())
		{
			if (pc != null)
			{
				pc.stopAllEffects();
				if (pc.hasSummon())
				{
					pc.getSummon().unSummon(pc);
				}
				
				_playersOnArena.add(pc.getObjectId());
				pc.teleToLocation(ARENAS[arena][0], ARENAS[arena][1], ARENAS[arena][2], 0, true);
			}
		}
	}
	
	/**
	 * Spawns the yeti NPCs into the world.<br>
	 * This method checks if any clans have been accepted.<br>
	 * It iterates through the required spawns and creates them if they do not exist.<br>
	 * Each spawned yeti is assigned a heading and a recurring task.
	 */
	protected void spawnYetis()
	{
		if ((_acceptedClans == null) || _acceptedClans.isEmpty())
		{
			return;
		}
		
		for (int i = 0; i < _acceptedClans.size(); i++)
		{
			if (_yetis[i] == null)
			{
				try
				{
					_yetis[i] = addSpawn(YETIS[i], YETIS_SPAWN[i][0], YETIS_SPAWN[i][1], YETIS_SPAWN[i][2], 0, false, 0, false);
					_yetis[i].setHeading(1);
					_task = ThreadPool.scheduleAtFixedRate(new GenerateTask(_yetis[i]), 10000, 300000);
				}
				catch (Exception e)
				{
					LOGGER.warning(getClass().getSimpleName() + ": Problem with spawnYetis: " + e.getMessage());
				}
			}
		}
	}
	
	/**
	 * Spawns the gourd entities into the designated arenas.<br>
	 * This method checks if there are at least two accepted clans before proceeding.<br>
	 * It iterates through the accepted clans to place each gourd at a specific coordinate.<br>
	 * Finally, it spawns the sweeper yetis and schedules a recurring task that refills the chests every 60 seconds.
	 */
	protected void spawnGourds()
	{
		if ((_acceptedClans == null) || _acceptedClans.isEmpty() || (_acceptedClans.size() < 2))
		{
			return;
		}
		
		for (int i = 0; i < _acceptedClans.size(); i++)
		{
			try
			{
				_gourds[i] = addSpawn(GOURDS[i], ARENAS[i][0] + 150, ARENAS[i][1] + 150, ARENAS[i][2], 1);
			}
			catch (Exception e)
			{
				LOGGER.warning(getClass().getSimpleName() + ": Problem with spawnGourds: " + e.getMessage());
			}
		}
		
		// Sweeper yetis are kept in chests, so unSpawnChests removes them as well.
		for (int[] element : SWEEPER_YETIS_SPAWN)
		{
			final Npc sweeper = addSpawn(SWEEPER_YETI, element[0], element[1], element[2], element[3], false, 0, false);
			if (sweeper != null)
			{
				chests.add(sweeper);
			}
		}
		
		_chesttask = ThreadPool.scheduleAtFixedRate(new ChestsSpawn(), 5000, 60000);
	}
	
	/**
	 * Removes all active yeti entities from the world.<br>
	 * This method iterates through the {@code _yetis} list and deletes each instance.<br>
	 * It also cancels any pending tasks associated with these entities.
	 */
	protected void unSpawnYetis()
	{
		if ((_acceptedClans == null) || _acceptedClans.isEmpty())
		{
			return;
		}
		
		for (int i = 0; i < _acceptedClans.size(); i++)
		{
			if (_yetis[i] != null)
			{
				_yetis[i].deleteMe();
			}
			
			if (_task != null)
			{
				_task.cancel(false);
				_task = null;
			}
		}
	}
	
	/**
	 * Removes the gourd entities from the game world.<br>
	 * This method checks if any gourds have been spawned and deletes them.<br>
	 * It iterates through the {@code _acceptedClans} list to perform the cleanup.
	 */
	protected void unSpawnGourds()
	{
		if ((_acceptedClans == null) || _acceptedClans.isEmpty())
		{
			return;
		}
		
		for (int i = 0; i < _acceptedClans.size(); i++)
		{
			final Npc gourd = _gourds[i];
			if ((gourd != null) && (gourd.getSpawn().getLastSpawn() != null))
			{
				gourd.getSpawn().getLastSpawn().deleteMe();
			}
		}
	}
	
	/**
	 * Removes all active chest entities from the world.<br>
	 * This method iterates through the {@code chests} list and calls {@code deleteMe()} on each {@code Npc}.<br>
	 * It also cancels any pending {@code _chesttask} and clears {@code chests}, so the next siege refills from zero.
	 */
	protected void unSpawnChests()
	{
		if (_chesttask != null)
		{
			_chesttask.cancel(false);
			_chesttask = null;
		}
		
		for (Npc chest : chests)
		{
			if (chest != null)
			{
				chest.deleteMe();
			}
		}
		
		chests.clear();
	}
	
	/**
	 * This method rearranges the positions of gourds in the arena.<br>
	 * It swaps the locations of NPCs based on the provided {@code index}.<br>
	 * The movement is handled by teleporting each NPC to a new coordinate.
	 * @param index The position used to determine how many gourds to move.
	 */
	private static void moveGourds(int index)
	{
		final Npc[] tempArray = _gourds;
		for (int i = 0; i < index; i++)
		{
			final Npc oldSpawn = _gourds[(index - 1) - i];
			final Npc curSpawn = tempArray[i];
			_gourds[(index - 1) - i] = curSpawn;
			
			final int newX = oldSpawn.getX();
			final int newY = oldSpawn.getY();
			final int newZ = oldSpawn.getZ();
			curSpawn.getSpawn().getLastSpawn().teleToLocation(newX, newY, newZ, 0, true);
		}
	}
	
	/**
	 * Reduces the health of a specific gourd.<br>
	 * This method targets the gourd at the given {@code index}.<br>
	 * It applies a damage amount of {@code 1000} to that entity.
	 * @param index The position of the gourd in the list.
	 * @param player The {@code Player} who is causing the reduction.
	 */
	private static void reduceGourdHp(int index, Player player)
	{
		final Npc gourd = _gourds[index];
		if ((gourd != null) && (gourd.getSpawn().getLastSpawn() != null))
		{
			gourd.getSpawn().getLastSpawn().reduceCurrentHp(1000, player, null);
		}
	}
	
	/**
	 * Increases the health of a specific gourd.<br>
	 * This method adds {@code 1000} to the current HP of the NPC at the given index.<br>
	 * It checks if the gourd and its spawn data are not {@code null} before updating.
	 * @param index The position of the gourd in the list.
	 */
	private static void increaseGourdHp(int index)
	{
		final Npc gourd = _gourds[index];
		if (gourd != null)
		{
			final Npc gourdNpc = gourd.getSpawn().getLastSpawn();
			if (gourdNpc != null)
			{
				gourdNpc.setCurrentHp(gourdNpc.getCurrentHp() + 1000);
			}
		}
	}
	
	/**
	 * Applies specific debuffs to players in the current arena.<br>
	 * This method checks if the {@code player} belongs to an accepted clan.<br>
	 * It iterates through party members and applies effects from the {@code DEBUFFS} list.
	 * @param player The {@code Player} who triggers the debuff logic.
	 * @param myArena The unique identifier for the current arena.
	 */
	private void castDebuffsOnEnemies(Player player, int myArena)
	{
		final Clan clan = player.getClan();
		if (_acceptedClans.contains(clan))
		{
			final int index = _acceptedClans.indexOf(clan);
			if (_playersOnArena.contains(player.getObjectId()))
			{
				for (Player pl : player.getParty().getMembers())
				{
					if (index != myArena)
					{
						continue;
					}
					
					if (pl != null)
					{
						for (Skill sk : DEBUFFS)
						{
							sk.applyEffects(pl, pl);
						}
					}
				}
			}
		}
	}
	
	/**
	 * Selects the clans that take part in the game once registration ends.<br>
	 * The owner takes part automatically and the other places go to the clans that submitted the most War Decrees.<br>
	 * A clan that is being dissolved is skipped and loses its decrees.
	 */
	private void selectClans()
	{
		_acceptedClans.clear();
		final Clan owner = ClanTable.getInstance().getClan(_hall.getOwnerId());
		if (owner != null)
		{
			_acceptedClans.add(owner);
		}
		
		final Map<Integer, Integer> candidates = new HashMap<>(_warDecreesCount);
		while ((_acceptedClans.size() < 4) && !candidates.isEmpty())
		{
			int bestClanId = 0;
			int bestCount = -1;
			for (Entry<Integer, Integer> entry : candidates.entrySet())
			{
				if (entry.getValue() > bestCount)
				{
					bestClanId = entry.getKey();
					bestCount = entry.getValue();
				}
			}
			
			candidates.remove(bestClanId);
			final Clan clan = ClanTable.getInstance().getClan(bestClanId);
			if ((clan == null) || (clan.getDissolvingExpiryTime() > 0))
			{
				_warDecreesCount.remove(bestClanId);
				continue;
			}
			
			if (!_acceptedClans.contains(clan))
			{
				_acceptedClans.add(clan);
			}
		}
		
		for (Clan clan : _acceptedClans)
		{
			clan.broadcastToOnlineMembers(new SystemMessage(SystemMessageId.YOU_HAVE_BEEN_REGISTERED_FOR_A_CLAN_HALL_WAR_PLEASE_MOVE_TO_THE_LEFT_SIDE_OF_THE_CLAN_HALL_S_ARENA_AND_GET_READY));
		}
	}
	
	/**
	 * Registers a {@code Clan} as an attacker in the siege.<br>
	 * This method handles adding the clan to the active list if {@code register} is {@code true}.<br>
	 * It also updates the attacker count using {@code updateAttacker}.
	 * @param clan The {@code Clan} object to be registered.
	 * @param count The number of members participating in the siege.
	 * @param register A boolean flag indicating whether to add or remove the clan from the list.
	 */
	private void registerClan(Clan clan, int count, boolean register)
	{
		if (register)
		{
			final SiegeClan sc = new SiegeClan(clan.getId(), SiegeClanType.ATTACKER);
			getAttackers().put(clan.getId(), sc);
			
			updateAttacker(clan.getId(), count, false);
		}
		else
		{
			updateAttacker(clan.getId(), 0, true);
		}
	}
	
	/**
	 * Updates the attacker list in the database.<br>
	 * It either inserts a new entry or deletes an existing one based on the {@code remove} flag.
	 * @param clanId The unique identifier of the clan.
	 * @param count The number of attackers to record.
	 * @param remove Set to {@code true} to delete the entry, or {@code false} to insert it.
	 */
	private void updateAttacker(int clanId, int count, boolean remove)
	{
		try (Connection con = DatabaseFactory.getConnection())
		{
			PreparedStatement statement;
			if (remove)
			{
				statement = con.prepareStatement("DELETE FROM rainbowsprings_attacker_list WHERE clanId = ?");
				statement.setInt(1, clanId);
			}
			else
			{
				statement = con.prepareStatement("INSERT INTO rainbowsprings_attacker_list VALUES (?,?)");
				statement.setInt(1, clanId);
				statement.setInt(2, count);
			}
			
			statement.execute();
			statement.close();
		}
		catch (Exception e)
		{
			LOGGER.warning(getClass().getSimpleName() + ": Problem with updateAttacker: " + e.getMessage());
		}
	}
	
	/**
	 * Loads the list of attackers from the database.<br>
	 * This method populates the {@code _warDecreesCount} map and the {@code _acceptedClans} list.<br>
	 * It handles potential exceptions by logging a warning message.
	 */
	@Override
	public void loadAttackers()
	{
		try (Connection con = DatabaseFactory.getConnection())
		{
			final PreparedStatement statement = con.prepareStatement("SELECT * FROM rainbowsprings_attacker_list");
			final ResultSet rset = statement.executeQuery();
			while (rset.next())
			{
				final int clanId = rset.getInt("clanId");
				final int count = rset.getInt("war_decrees_count");
				_warDecreesCount.put(clanId, count);
			}
			
			// After a restart during the waiting time the participants are selected again.
			if (_hall.isWaitingBattle())
			{
				selectClans();
			}
			
			rset.close();
			statement.close();
		}
		catch (Exception e)
		{
			LOGGER.warning(getClass().getSimpleName() + ".loadAttackers()->" + e.getMessage());
		}
	}
	
	/**
	 * Clears the attacker list from the database.<br>
	 * This method removes all entries in the {@code rainbowsprings_attacker_list} table.<br>
	 * It handles potential exceptions by logging a warning.
	 */
	private void clearTables()
	{
		try (Connection con = DatabaseFactory.getConnection())
		{
			final PreparedStatement stat1 = con.prepareStatement("DELETE FROM rainbowsprings_attacker_list");
			stat1.execute();
			stat1.close();
		}
		catch (Exception e)
		{
			LOGGER.warning(getClass().getSimpleName() + ".clearTables()->" + e.getMessage());
		}
	}
	
	protected class ChestsSpawn implements Runnable
	{
		@Override
		public void run()
		{
			for (int arena = 0; arena < _acceptedClans.size(); arena++)
			{
				int boxes = 0;
				boolean hasMimicA = false;
				boolean hasMimicB = false;
				for (Npc chest : chests)
				{
					if (chest.getVariables().getInt("RS_ARENA", -1) != arena)
					{
						continue;
					}
					
					switch (chest.getId())
					{
						case TREASURE_BOX:
						{
							boxes++;
							break;
						}
						case CHEST:
						{
							hasMimicA = true;
							break;
						}
						case CHEST_MIMIC_B:
						{
							hasMimicB = true;
							break;
						}
					}
				}
				
				// Ten treasure boxes and one of each mimic stand in every arena.
				while (boxes < TREASURE_BOXES_PER_ARENA)
				{
					spawnChest(TREASURE_BOX, arena);
					boxes++;
				}
				
				if (!hasMimicA)
				{
					spawnChest(CHEST, arena);
				}
				
				if (!hasMimicB)
				{
					spawnChest(CHEST_MIMIC_B, arena);
				}
			}
		}
		
		private void spawnChest(int npcId, int arena)
		{
			final Npc chest = addSpawn(npcId, CHESTS_SPAWN[arena][0] + getRandom(-400, 400), CHESTS_SPAWN[arena][1] + getRandom(-400, 400), CHESTS_SPAWN[arena][2], 0, false, 0, false);
			if (chest != null)
			{
				chest.getVariables().set("RS_ARENA", arena);
				chests.add(chest);
			}
		}
	}
	
	protected class GenerateTask implements Runnable
	{
		protected final Npc _npc;
		
		protected GenerateTask(Npc npc)
		{
			_npc = npc;
		}
		
		@Override
		public void run()
		{
			_generated = getRandom(WORLD_LIST.length);
			final Word word = WORLD_LIST[_generated];
			final ExShowScreenMessage msg = new ExShowScreenMessage(word.getName(), 5000);
			final int region = MapRegionData.getInstance().getMapRegionLocId(_npc.getX(), _npc.getY());
			for (Player player : World.getPlayers())
			{
				if ((region == MapRegionData.getInstance().getMapRegionLocId(player.getX(), player.getY())) && LocationUtil.checkIfInRange(750, _npc, player, false))
				{
					player.sendPacket(msg);
				}
			}
		}
	}
	
	/**
	 * Generates a random integer that is not equal to a specific value.<br>
	 * It attempts to find a unique number by looping until the condition is met.
	 * @param size The range used for generating the random number.
	 * @param ex The value to avoid when picking a random number.
	 * @return A random integer that does not match {@code ex}.
	 */
	private int rndEx(int size, int ex)
	{
		int rnd = Integer.MIN_VALUE;
		for (int i = 0; i < Byte.MAX_VALUE; i++)
		{
			rnd = Rnd.get(size);
			if (rnd != ex)
			{
				break;
			}
		}
		
		return rnd;
	}
	
	/**
	 * Retrieves the winning clan of the siege.
	 * @return the {@code Clan} that won the event
	 */
	@Override
	public Clan getWinner()
	{
		return _winner;
	}
	
	/**
	 * This is the main entry point for the application.<br>
	 * It initializes a new instance of {@code RainbowSpringsChateau}.
	 * @param args The command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new RainbowSpringsChateau();
	}
}
