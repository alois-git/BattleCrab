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
package conquerablehalls.WildBeastReserve;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.util.ArrayList;
import java.util.Collection;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;

import org.l2jmobius.commons.database.DatabaseFactory;
import org.l2jmobius.commons.threads.ThreadPool;
import org.l2jmobius.gameserver.cache.HtmCache;
import org.l2jmobius.gameserver.data.sql.ClanHallTable;
import org.l2jmobius.gameserver.data.sql.ClanTable;
import org.l2jmobius.gameserver.data.xml.NpcData;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.enums.player.TeleportWhereType;
import org.l2jmobius.gameserver.entity.actor.instance.Defender;
import org.l2jmobius.gameserver.entity.actor.templates.NpcTemplate;
import org.l2jmobius.gameserver.entity.clan.Clan;
import org.l2jmobius.gameserver.entity.clan.ClanMember;
import org.l2jmobius.gameserver.entity.item.enums.ItemProcessType;
import org.l2jmobius.gameserver.entity.spawns.Spawn;
import org.l2jmobius.gameserver.entity.zone.type.ResidenceHallTeleportZone;
import org.l2jmobius.gameserver.managers.CHSiegeManager;
import org.l2jmobius.gameserver.managers.ZoneManager;
import org.l2jmobius.gameserver.mechanics.siege.SiegeClan;
import org.l2jmobius.gameserver.mechanics.siege.SiegeClanType;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.ClanHallSiegeEngine;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.SiegeStatus;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;
import org.l2jmobius.gameserver.network.serverpackets.SystemMessage;

/**
 * Handles the siege mechanics and logic for the {@code WildBeastReserve} clan hall.<br>
 * This class manages specific behaviors, NPC spawning, and zone rules unique to this location.
 * @author LordWinter, Mobius
 */
public class WildBeastReserve extends ClanHallSiegeEngine
{
	private static final String SQL_LOAD_ATTACKERS = "SELECT * FROM siegable_hall_flagwar_attackers WHERE hall_id = ?";
	private static final String SQL_SAVE_ATTACKER = "INSERT INTO siegable_hall_flagwar_attackers_members VALUES (?,?,?)";
	private static final String SQL_LOAD_MEMEBERS = "SELECT object_id FROM siegable_hall_flagwar_attackers_members WHERE clan_id = ?";
	private static final String SQL_SAVE_CLAN = "INSERT INTO siegable_hall_flagwar_attackers VALUES(?,?,?,?)";
	private static final String SQL_SAVE_NPC = "UPDATE siegable_hall_flagwar_attackers SET npc = ? WHERE clan_id = ?";
	private static final String SQL_CLEAR_CLAN = "DELETE FROM siegable_hall_flagwar_attackers WHERE hall_id = ?";
	private static final String SQL_CLEAR_CLAN_ATTACKERS = "DELETE FROM siegable_hall_flagwar_attackers_members WHERE hall_id = ?";
	
	private static final int ROYAL_FLAG = 35606;
	private static final int FLAG_RED = 35607;
	
	private static final int ALLY_1 = 35618;
	private static final int ALLY_2 = 35619;
	private static final int ALLY_3 = 35620;
	private static final int ALLY_4 = 35621;
	private static final int ALLY_5 = 35622;
	
	private static final int TELEPORT_1 = 35612;
	
	private static final int MESSENGER = 35627;
	
	protected static final int[] OUTTER_DOORS_TO_OPEN =
	{
		21150003,
		21150004
	};
	protected static final int[] INNER_DOORS_TO_OPEN =
	{
		21150001,
		21150002
	};
	private static final Location[] FLAG_COORDS =
	{
		new Location(56963, -92211, -1303, 60611),
		new Location(58090, -91641, -1303, 47274),
		new Location(58908, -92556, -1303, 34450),
		new Location(58336, -93600, -1303, 21100),
		new Location(57152, -93360, -1303, 8400),
		new Location(59116, -93251, -1302, 31000),
		new Location(56432, -92864, -1303, 64000)
	};
	
	private static final ResidenceHallTeleportZone[] TELE_ZONES = new ResidenceHallTeleportZone[6];
	static
	{
		final Collection<ResidenceHallTeleportZone> zoneList = ZoneManager.getInstance().getAllZones(ResidenceHallTeleportZone.class);
		for (ResidenceHallTeleportZone teleZone : zoneList)
		{
			if (teleZone.getResidenceId() != BEAST_FARM)
			{
				continue;
			}
			
			final int id = teleZone.getResidenceZoneId();
			if ((id < 0) || (id >= 6))
			{
				continue;
			}
			
			TELE_ZONES[id] = teleZone;
		}
	}
	
	private static final int QUEST_REWARD = 8293;
	private static final int STONE = 8084;
	
	private static final Location CENTER = new Location(57762, -92696, -1359, 0);
	
	protected static final Map<Integer, ClanData> _data = new HashMap<>();
	private Clan _winner;
	private boolean _firstPhase;
	
	/**
	 * Initializes the {@code WildBeastReserve} instance.<br>
	 * Sets up required NPCs and interaction IDs for the area.<br>
	 * Configures spawn points and kill events for allies.<br>
	 * Retrieves the current winner from the {@code ClanTable}.
	 */
	public WildBeastReserve()
	{
		super(BEAST_FARM);
		
		addStartNpc(MESSENGER);
		addFirstTalkId(MESSENGER);
		addTalkId(MESSENGER);
		
		for (int i = 0; i < 6; i++)
		{
			addFirstTalkId(TELEPORT_1 + i);
		}
		
		addKillId(ALLY_1);
		addKillId(ALLY_2);
		addKillId(ALLY_3);
		addKillId(ALLY_4);
		addKillId(ALLY_5);
		
		addSpawnId(ALLY_1);
		addSpawnId(ALLY_2);
		addSpawnId(ALLY_3);
		addSpawnId(ALLY_4);
		addSpawnId(ALLY_5);
		
		_winner = ClanTable.getInstance().getClan(_hall.getOwnerId());
	}
	
	/**
	 * Handles various events for the Wild Beast Reserve hall.<br>
	 * It processes registration, NPC selection, and member management.<br>
	 * The method returns the appropriate HTML text based on the event type.
	 * @param event The name of the event to process.
	 * @param npc The {@code Npc} object involved in the event.
	 * @param player The {@code Player} who triggered the event.
	 * @return A {@code String} containing the HTML response or {@code null}.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		String htmltext = event;
		final Clan clan = player.getClan();
		
		// The owner clan stands on the roster for the whole registration, it registers its defenders and picks its NPC like the challengers.
		if ((clan != null) && isRegistrationOpen() && (clan.getId() == _hall.getOwnerId()) && !_data.containsKey(clan.getId()) && (event.startsWith("RegisterMember") || event.startsWith("Select_NPC")))
		{
			registerClan(clan);
		}
		
		if (event.startsWith("Register "))
		{
			if (!isRegistrationOpen())
			{
				if (_hall.isInSiege())
				{
					htmltext = "35627-02.htm";
				}
				else
				{
					sendRegistrationPageDate(player);
					return null;
				}
			}
			else if ((clan == null) || !player.isClanLeader())
			{
				htmltext = "35627-03.htm";
			}
			else if (getChallengerCount() >= 5)
			{
				htmltext = "35627-04.htm";
			}
			else if (CHSiegeManager.getInstance().isClanBusy(clan, _hall))
			{
				player.sendPacket(SystemMessageId.YOUR_APPLICATION_HAS_BEEN_DENIED_BECAUSE_YOU_HAVE_ALREADY_SUBMITTED_A_REQUEST_FOR_ANOTHER_SIEGE_BATTLE);
				return null;
			}
			else if (checkIsAttacker(clan))
			{
				htmltext = "35627-05.htm";
			}
			else if (_hall.getOwnerId() == clan.getId())
			{
				htmltext = "35627-06.htm";
			}
			else
			{
				final String[] arg = event.split(" ");
				if (arg.length >= 2)
				{
					if (arg[1].equals("wQuest"))
					{
						if (player.destroyItemByItemId(ItemProcessType.QUEST, QUEST_REWARD, 1, player, true))
						{
							registerClan(clan);
							htmltext = getFlagHtml(_data.get(clan.getId()).flag);
						}
						else
						{
							htmltext = "35627-07.htm";
						}
					}
					else if (arg[1].equals("wFee") && canPayRegistration())
					{
						if (player.reduceAdena(ItemProcessType.FEE, 200000, player, true))
						{
							registerClan(clan);
							htmltext = getFlagHtml(_data.get(clan.getId()).flag);
						}
						else
						{
							htmltext = "35627-08.htm";
						}
					}
				}
			}
		}
		else if (event.startsWith("Select_NPC"))
		{
			if ((clan == null) || !player.isClanLeader())
			{
				htmltext = "35627-09.htm";
			}
			else if (!_data.containsKey(clan.getId()))
			{
				htmltext = "35627-10.htm";
			}
			else
			{
				final String[] var = event.split(" ");
				if (var.length >= 2)
				{
					int id = 0;
					try
					{
						id = Integer.parseInt(var[1]);
					}
					catch (Exception e)
					{
						LOGGER.warning(getClass().getSimpleName() + "->select_clan_npc->Wrong mahum warrior id: " + var[1]);
					}
					
					if ((id > 0) && ((htmltext = getAllyHtml(id)) != null))
					{
						final int clanId = clan.getId();
						_data.get(clanId).npc = id;
						saveNpc(id, clanId);
					}
				}
				else
				{
					LOGGER.warning(getClass().getSimpleName() + " Siege: Not enough parameters to save clan npc for clan: " + clan.getName());
				}
			}
		}
		else if (event.startsWith("View"))
		{
			ClanData cd = null;
			if (clan == null)
			{
				htmltext = "35627-10.htm";
			}
			else if ((cd = _data.get(clan.getId())) == null)
			{
				htmltext = "35627-03.htm";
			}
			else if (cd.npc == 0)
			{
				htmltext = "35627-11.htm";
			}
			else
			{
				htmltext = getAllyHtml(cd.npc);
			}
		}
		else if (event.startsWith("RegisterMember"))
		{
			if (clan == null)
			{
				htmltext = "35627-10.htm";
			}
			else if (!isRegistrationOpen())
			{
				htmltext = "35627-02.htm";
			}
			else if (!_data.containsKey(clan.getId()))
			{
				htmltext = "35627-03.htm";
			}
			else if (_data.get(clan.getId()).players.size() >= 18)
			{
				htmltext = "35627-12.htm";
			}
			else
			{
				final int clanId = clan.getId();
				final ClanData data = _data.get(clanId);
				final Integer objectId = player.getObjectId();
				// The leader is listed on clan registration, nobody is stored twice.
				if (!data.players.contains(objectId))
				{
					data.players.add(objectId);
					saveMember(clanId, objectId);
				}
				
				if (data.npc == 0)
				{
					htmltext = "35627-11.htm";
				}
				else
				{
					htmltext = "35627-13.htm";
				}
			}
		}
		else if (event.startsWith("Attackers"))
		{
			if (_hall.isRegistering())
			{
				sendRegistrationPageDate(player);
				return null;
			}
			
			htmltext = HtmCache.getInstance().getHtm(player, "data/scripts/conquerablehalls/WildBeastReserve/35627-14.htm");
			int i = 1;
			for (Entry<Integer, ClanData> clanData : _data.entrySet())
			{
				final Clan attacker = ClanTable.getInstance().getClan(clanData.getKey());
				if (attacker == null)
				{
					continue;
				}
				
				htmltext = htmltext.replaceAll("%clan" + i + "%", attacker.getName());
				htmltext = htmltext.replaceAll("%clanMem" + i + "%", String.valueOf(clanData.getValue().players.size()));
				i++;
			}
			
			if (_data.size() < 5)
			{
				for (int c = i; c <= 5; c++)
				{
					htmltext = htmltext.replaceAll("%clan" + c + "%", "Empty pos. ");
					htmltext = htmltext.replaceAll("%clanMem" + c + "%", String.valueOf(0));
				}
			}
		}
		else if (event.startsWith("CheckQuest"))
		{
			if ((clan == null) || (clan.getLevel() < 4))
			{
				htmltext = "35627-23.htm";
			}
			else if (!player.isClanLeader())
			{
				htmltext = "35627-24.htm";
			}
			else if ((clan.getHideoutId() > 0) || (clan.getCastleId() > 0))
			{
				htmltext = "35627-25.htm";
			}
			else if (!_hall.isWaitingBattle())
			{
				sendRegistrationPageDate(player);
				return null;
			}
			else if (player.getInventory().getItemByItemId(QUEST_REWARD) != null)
			{
				htmltext = "35627-26.htm";
			}
			else
			{
				if (player.getInventory().getInventoryItemCount(STONE, -1) >= 10)
				{
					htmltext = "35627-22a.htm";
				}
				else
				{
					htmltext = "35627-22.htm";
				}
			}
		}
		
		return htmltext;
	}
	
	/**
	 * Handles the initial interaction between a {@code Player} and an {@code Npc}.<br>
	 * It checks if the player is interacting with the messenger or a teleport NPC.<br>
	 * The method returns the appropriate HTML file path based on the interaction type.
	 * @param npc The {@code Npc} that was interacted with.
	 * @param player The {@code Player} who initiated the talk.
	 * @return A {@code String} representing the path to the HTML message to display.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		final int npcId = npc.getId();
		if (npcId == MESSENGER)
		{
			if (!checkIsAttacker(player.getClan()))
			{
				final Clan clan = ClanTable.getInstance().getClan(_hall.getOwnerId());
				final NpcHtmlMessage html = new NpcHtmlMessage(npc.getObjectId());
				html.setFile(player, "data/scripts/conquerablehalls/WildBeastReserve/35627-00.htm");
				html.replace("%clanName%", clan == null ? "no owner" : clan.getName());
				player.sendPacket(html);
			}
			else
			{
				return "35627-01.htm";
			}
		}
		else
		{
			final int index = npcId - TELEPORT_1;
			if ((index == 0) && _firstPhase)
			{
				return "35612-00.htm";
			}
			
			TELE_ZONES[index].checkTeleportTask();
			return "35612-01.htm";
		}
		
		return "";
	}
	
	/**
	 * This method is called when an {@code Npc} is killed during a siege.<br>
	 * It updates the participant list and checks for mission completion.<br>
	 * If specific conditions are met, it may end the siege or transition to the next phase.
	 * @param npc The {@code Npc} that was killed.
	 * @param killer The {@code Player} who killed the {@code Npc}.
	 * @param isSummon Indicates whether the kill was from a summon.
	 */
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		if (_hall.isInSiege())
		{
			// Only the clan whose own NPC fell leaves the area, several clans may protect the same NPC type.
			for (Entry<Integer, ClanData> entry : _data.entrySet())
			{
				final ClanData data = entry.getValue();
				if ((data.warrior != null) && (data.warrior.getSpawn() == npc.getSpawn()))
				{
					removeParticipant(entry.getKey(), true);
					break;
				}
			}
			
			synchronized (this)
			{
				final List<Integer> clanIds = new ArrayList<>(_data.keySet());
				if (_firstPhase)
				{
					final int hallOwnerId = _hall.getOwnerId();
					if (clanIds.size() == 1)
					{
						// Without a previous owner the preliminary winner takes the hall.
						_missionAccomplished = true;
						_winner = ClanTable.getInstance().getClan(clanIds.get(0));
						cancelSiegeTask();
						endSiege();
					}
					else if ((_data.size() == 2) && (hallOwnerId > 0))
					{
						cancelSiegeTask();
						_firstPhase = false;
						_hall.getSiegeZone().setActive(false);
						for (int doorId : INNER_DOORS_TO_OPEN)
						{
							_hall.openCloseDoor(doorId, true);
						}
						
						for (ClanData data : _data.values())
						{
							doUnSpawns(data);
						}
						
						ThreadPool.schedule(() ->
						{
							for (int doorId : INNER_DOORS_TO_OPEN)
							{
								_hall.openCloseDoor(doorId, false);
							}
							
							for (Entry<Integer, ClanData> e : _data.entrySet())
							{
								doSpawns(e.getKey(), e.getValue());
							}
							
							_hall.getSiegeZone().setActive(true);
						}, 300000);
					}
				}
				else
				{
					_missionAccomplished = true;
					_winner = ClanTable.getInstance().getClan(clanIds.get(0));
					removeParticipant(clanIds.get(0), false);
					endSiege();
				}
			}
		}
	}
	
	/**
	 * This method is called when an {@code Npc} spawns.<br>
	 * It sets the AI intention of the NPC to move toward the center.
	 * @param npc The {@code Npc} instance that was spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		npc.getAI().setIntentionMoveTo(CENTER);
	}
	
	/**
	 * Retrieves the winning clan of the siege.
	 * @return the {@code Clan} object that won the event.
	 */
	@Override
	public Clan getWinner()
	{
		return _winner;
	}
	
	/**
	 * Prepares the hall for a new siege event.<br>
	 * This method registers the current owner and banishes all foreigners.<br>
	 * It also broadcasts a system message to all online players.<br>
	 * Finally, it updates the siege status and schedules the start task.
	 */
	@Override
	public void prepareOwner()
	{
		final int ownerId = _hall.getOwnerId();
		if ((ownerId > 0) && !_data.containsKey(ownerId))
		{
			registerClan(ClanTable.getInstance().getClan(ownerId));
		}
		
		_hall.banishForeigners();
		final SystemMessage msg = new SystemMessage(SystemMessageId.THE_REGISTRATION_TERM_FOR_S1_HAS_ENDED);
		msg.addString(ClanHallTable.getInstance().getClanHallById(_hall.getId()).getName());
		World.broadcastToAllOnlinePlayers(msg);
		_hall.updateSiegeStatus(SiegeStatus.WAITING_BATTLE);
		
		_siegeTask = ThreadPool.schedule(new SiegeStarts(), 3600000);
	}
	
	/**
	 * Initiates the siege process for the hall.<br>
	 * This method checks if there are enough attackers to proceed.<br>
	 * It opens the outer doors and teleports the owner's members to the spawn location.<br>
	 * The actual siege logic starts after a 5 minute delay.
	 */
	@Override
	public void startSiege()
	{
		if (getAttackers().size() < 2)
		{
			onSiegeEnds();
			getAttackers().clear();
			_hall.updateNextSiege();
			final SystemMessage sm = new SystemMessage(SystemMessageId.THE_SIEGE_OF_S1_HAS_BEEN_CANCELED_DUE_TO_LACK_OF_INTEREST);
			sm.addString(ClanHallTable.getInstance().getClanHallById(_hall.getId()).getName());
			World.broadcastToAllOnlinePlayers(sm);
			return;
		}
		
		for (int door : OUTTER_DOORS_TO_OPEN)
		{
			_hall.openCloseDoor(door, true);
		}
		
		if (_hall.getOwnerId() > 0)
		{
			final Clan owner = ClanTable.getInstance().getClan(_hall.getOwnerId());
			final Location loc = _hall.getZone().getSpawns().get(0);
			for (ClanMember member : owner.getMembers())
			{
				if (member != null)
				{
					final Player player = member.getPlayer();
					if ((player != null) && player.isOnline())
					{
						player.teleToLocation(loc, false);
					}
				}
			}
		}
		
		ThreadPool.schedule(() ->
		{
			for (int door : OUTTER_DOORS_TO_OPEN)
			{
				_hall.openCloseDoor(door, false);
			}
			
			super.startSiege();
			_hall.getZone().banishNonSiegeParticipants();
		}, 300000);
	}
	
	/**
	 * This method initializes the siege for all registered clans.<br>
	 * It triggers {@code doSpawns} and {@code fillPlayerList} for each clan in the data map.<br>
	 * If an error occurs during initialization, it calls {@code endSiege}.
	 */
	@Override
	public void onSiegeStarts()
	{
		for (Entry<Integer, ClanData> clan : _data.entrySet())
		{
			try
			{
				final int clanId = clan.getKey();
				final ClanData data = clan.getValue();
				// The owner clan waits out the preliminary round, its NPC only joins the final round.
				if (clanId != _hall.getOwnerId())
				{
					doSpawns(clanId, data);
				}
				
				fillPlayerList(data);
				
				// Only the registered members take part, the rest of the clan stays out of the battle.
				final Clan participant = ClanTable.getInstance().getClan(clanId);
				if (participant != null)
				{
					for (Player member : participant.getOnlineMembers(0))
					{
						if (!data.players.contains(member.getObjectId()))
						{
							member.setSiegeState((byte) 0);
							member.broadcastUserInfo();
							member.setInHideoutSiege(false);
						}
					}
				}
			}
			catch (Exception e)
			{
				endSiege();
				LOGGER.warning(getClass().getSimpleName() + ": Problems in siege initialization! " + e.getMessage());
			}
		}
	}
	
	/**
	 * Ends the current siege event.<br>
	 * This method clears the hall ownership and frees resources.<br>
	 * It also calls the superclass {@code endSiege()} method.
	 */
	@Override
	public void endSiege()
	{
		// A draw leaves the hall with its previous owner.
		final int ownerId = _hall.getOwnerId();
		if ((ownerId > 0) && _missionAccomplished)
		{
			final Clan clan = ClanTable.getInstance().getClan(ownerId);
			clan.setHideoutId(0);
			_hall.free();
		}
		
		super.endSiege();
	}
	
	/**
	 * This method is called when a siege event finishes.<br>
	 * It removes all participants from the active data.<br>
	 * It also clears the internal tables used during the siege.
	 */
	@Override
	public void onSiegeEnds()
	{
		if (!_data.isEmpty())
		{
			for (int clanId : _data.keySet())
			{
				if (_hall.getOwnerId() == clanId)
				{
					removeParticipant(clanId, false);
				}
				else
				{
					removeParticipant(clanId, true);
				}
			}
		}
		
		clearTables();
	}
	
	/**
	 * Retrieves the correct spawn location for a specific player.<br>
	 * The owner receives the primary spawn point.<br>
	 * Challengers receive a spawn based on their assigned flag.
	 * @param player The {@code Player} requesting the spawn location.
	 * @return The {@code Location} where the player should spawn, or {@code null}.
	 */
	@Override
	public Location getInnerSpawnLoc(Player player)
	{
		Location loc = null;
		final int clanId = player.getClanId();
		if (clanId == _hall.getOwnerId())
		{
			loc = _hall.getZone().getSpawns().get(0);
		}
		else
		{
			final ClanData cd = _data.get(clanId);
			if (cd != null)
			{
				final int index = cd.flag - FLAG_RED;
				if ((index >= 0) && (index <= 4))
				{
					loc = _hall.getZone().getChallengerSpawns().get(index);
				}
				else
				{
					throw new ArrayIndexOutOfBoundsException();
				}
			}
		}
		
		return loc;
	}
	
	/**
	 * Checks if the current conditions allow for a flag to be planted.<br>
	 * This method currently always returns {@code false}.
	 * @return {@code true} if a flag can be planted, otherwise {@code false}.
	 */
	@Override
	public boolean canPlantFlag()
	{
		return false;
	}
	
	/**
	 * Checks if the door can be automatically attacked.<br>
	 * This method currently always returns {@code false}.
	 * @return {@code true} if the door is auto-attackable, otherwise {@code false}.
	 */
	@Override
	public boolean doorIsAutoAttackable()
	{
		return false;
	}
	
	/**
	 * Spawns the flag and warrior NPCs for a specific clan.<br>
	 * This method handles the creation of instances based on the current phase.<br>
	 * It also configures respawn delays and sets up ally lists for the guards.
	 * @param clanId The unique identifier of the clan.
	 * @param data The {@code ClanData} object containing NPC templates and player information.
	 */
	void doSpawns(int clanId, ClanData data)
	{
		try
		{
			final NpcTemplate mahumTemplate = NpcData.getInstance().getTemplate(data.npc);
			final NpcTemplate flagTemplate = NpcData.getInstance().getTemplate(data.flag);
			if (flagTemplate == null)
			{
				LOGGER.warning(getClass().getSimpleName() + ": Flag NpcTemplate[" + data.flag + "] does not exist!");
				throw new NullPointerException();
			}
			else if (mahumTemplate == null)
			{
				LOGGER.warning(getClass().getSimpleName() + ": Ally NpcTemplate[" + data.npc + "] does not exist!");
				throw new NullPointerException();
			}
			
			int index = 0;
			if (_firstPhase)
			{
				index = data.flag - FLAG_RED;
			}
			else
			{
				index = clanId == _hall.getOwnerId() ? 5 : 6;
			}
			
			final Location loc = FLAG_COORDS[index];
			
			data.flagInstance = addSpawn(flagTemplate.getId(), loc);
			final Spawn flagSpawn = data.flagInstance.getSpawn();
			flagSpawn.setRespawnDelay(10000);
			flagSpawn.startRespawn();
			
			data.warrior = addSpawn(mahumTemplate.getId(), loc);
			data.warrior.setCrestClanId(clanId);
			data.warrior.broadcastInfo();
			final Spawn warriorSpawn = data.warrior.getSpawn();
			warriorSpawn.setRespawnDelay(10000);
			warriorSpawn.startRespawn();
			
			((Defender) warriorSpawn.getLastSpawn()).getAlly().addAll(data.players);
		}
		catch (Exception e)
		{
			LOGGER.warning(getClass().getSimpleName() + ": Could not make clan spawns: " + e.getMessage());
		}
	}
	
	/**
	 * Populates the {@code playersInstance} list with active {@code Player} objects.<br>
	 * It iterates through all IDs stored in the {@code data} object.<br>
	 * Only non-null players are added to the collection.
	 * @param data The {@code ClanData} containing the player IDs to process.
	 */
	private void fillPlayerList(ClanData data)
	{
		for (int objId : data.players)
		{
			final Player player = World.getPlayer(objId);
			if (player != null)
			{
				data.playersInstance.add(player);
			}
		}
	}
	
	/**
	 * @return the number of registered clans other than the owner clan
	 */
	private int getChallengerCount()
	{
		return _data.size() - (_data.containsKey(_hall.getOwnerId()) ? 1 : 0);
	}
	
	/**
	 * Registers a new {@code Clan} as an attacker in the siege.<br>
	 * This method initializes the {@code SiegeClan} object and saves the leader data.<br>
	 * It also assigns a unique flag to the clan data.
	 * @param clan The {@code Clan} object to be registered.
	 */
	private void registerClan(Clan clan)
	{
		final int clanId = clan.getId();
		final SiegeClan sc = new SiegeClan(clanId, SiegeClanType.ATTACKER);
		getAttackers().put(clanId, sc);
		
		final ClanData data = new ClanData();
		// Challengers take the five colour flags in order, the owner clan raises the winner flag.
		data.flag = (clanId == _hall.getOwnerId()) ? ROYAL_FLAG : (FLAG_RED + getChallengerCount());
		final int leaderId = clan.getLeaderId();
		data.players.add(leaderId);
		_data.put(clanId, data);
		
		saveClan(clanId, data.flag);
		saveMember(clanId, leaderId);
	}
	
	/**
	 * Stops the respawning of specific entities.<br>
	 * This method removes the last spawned instances for both the flag and the warrior.
	 * @param data The {@code ClanData} containing the instance information.
	 */
	private void doUnSpawns(ClanData data)
	{
		if (data.flagInstance != null)
		{
			final Spawn flagInstanceSpawn = data.flagInstance.getSpawn();
			flagInstanceSpawn.stopRespawn();
			flagInstanceSpawn.getLastSpawn().deleteMe();
		}
		
		if (data.warrior != null)
		{
			final Spawn warriorSpawn = data.warrior.getSpawn();
			warriorSpawn.stopRespawn();
			warriorSpawn.getLastSpawn().deleteMe();
		}
	}
	
	/**
	 * Removes a participant from the reserve data.<br>
	 * This method cleans up spawn points and clears player lists.<br>
	 * It optionally teleports players to town if requested.
	 * @param clanId The unique identifier of the clan to remove.
	 * @param teleport Set to {@code true} to move all participants to town.
	 */
	private void removeParticipant(int clanId, boolean teleport)
	{
		final ClanData dat = _data.remove(clanId);
		if (dat != null)
		{
			if (dat.flagInstance != null)
			{
				final Spawn flagSpawn = dat.flagInstance.getSpawn();
				flagSpawn.stopRespawn();
				if (flagSpawn.getLastSpawn() != null)
				{
					flagSpawn.getLastSpawn().deleteMe();
				}
			}
			
			if (dat.warrior != null)
			{
				final Spawn warriorSpawn = dat.warrior.getSpawn();
				warriorSpawn.stopRespawn();
				if (warriorSpawn.getLastSpawn() != null)
				{
					warriorSpawn.getLastSpawn().deleteMe();
				}
			}
			
			dat.players.clear();
			
			if (teleport)
			{
				for (Player player : dat.playersInstance)
				{
					if (player != null)
					{
						player.teleToLocation(TeleportWhereType.TOWN);
					}
				}
			}
			
			dat.playersInstance.clear();
		}
	}
	
	/**
	 * Registration only opens in the last hour before it ends, retail "Registration begins an hour before the Clan Hall War".
	 * @return {@code true} while clans can register for the war, {@code false} otherwise.
	 */
	private boolean isRegistrationOpen()
	{
		return _hall.isRegistering() && ((_hall.getNextSiegeTime() - System.currentTimeMillis()) <= (getRegistrationLeadTime() + 3600000));
	}
	
	/**
	 * Checks if the player is allowed to pay for registration.<br>
	 * This method currently always returns {@code true}.
	 * @return {@code true} if registration payment is allowed, {@code false} otherwise.
	 */
	public boolean canPayRegistration()
	{
		return true;
	}
	
	/**
	 * Sends the registration page data to the player.<br>
	 * This method displays the next siege date in an HTML message.
	 * @param player The {@code Player} who will receive the message.
	 */
	private void sendRegistrationPageDate(Player player)
	{
		final NpcHtmlMessage msg = new NpcHtmlMessage(5);
		msg.setFile(player, "data/scripts/conquerablehalls/WildBeastReserve/35627-15.htm");
		msg.replace("%nextSiege%", _hall.getSiegeDate().getTime().toString());
		player.sendPacket(msg);
	}
	
	/**
	 * Retrieves the HTML file name for a specific flag.<br>
	 * This method maps an integer {@code flag} to its corresponding web page.
	 * @param flag The unique identifier for the flag.
	 * @return The name of the HTML file as a {@code String}.
	 */
	public String getFlagHtml(int flag)
	{
		String result = "35627-15a.htm";
		switch (flag)
		{
			case 35607:
			{
				result = "35627-16.htm";
				break;
			}
			case 35608:
			{
				result = "35627-17.htm";
				break;
			}
			case 35609:
			{
				result = "35627-18.htm";
				break;
			}
			case 35610:
			{
				result = "35627-19.htm";
				break;
			}
			case 35611:
			{
				result = "35627-20.htm";
				break;
			}
		}
		
		return result;
	}
	
	/**
	 * Retrieves the HTML file name for a specific ally.<br>
	 * This method maps an ally ID to its corresponding web resource.
	 * @param ally The unique identifier of the ally.
	 * @return The name of the HTML file as a {@code String}.
	 */
	public String getAllyHtml(int ally)
	{
		String result = null;
		switch (ally)
		{
			case 35618:
			{
				result = "35627-16a.htm";
				break;
			}
			case 35619:
			{
				result = "35627-17a.htm";
				break;
			}
			case 35620:
			{
				result = "35627-18a.htm";
				break;
			}
			case 35621:
			{
				result = "35627-19a.htm";
				break;
			}
			case 35622:
			{
				result = "35627-20a.htm";
				break;
			}
		}
		
		return result;
	}
	
	/**
	 * Loads the list of attacking clans from the database.<br>
	 * This method populates the internal attacker data for the current hall.<br>
	 * It also triggers the loading of individual members for each clan.
	 */
	@Override
	public void loadAttackers()
	{
		try (Connection con = DatabaseFactory.getConnection())
		{
			final PreparedStatement statement = con.prepareStatement(SQL_LOAD_ATTACKERS);
			statement.setInt(1, _hall.getId());
			final ResultSet rset = statement.executeQuery();
			while (rset.next())
			{
				final int clanId = rset.getInt("clan_id");
				if (ClanTable.getInstance().getClan(clanId) == null)
				{
					LOGGER.warning(getClass().getSimpleName() + ": Loaded an unexistent clan as attacker! Clan Id: " + clanId);
					continue;
				}
				
				final int flag = rset.getInt("flag");
				final int npc = rset.getInt("npc");
				final SiegeClan sc = new SiegeClan(clanId, SiegeClanType.ATTACKER);
				getAttackers().put(clanId, sc);
				
				final ClanData data = new ClanData();
				data.flag = flag;
				data.npc = npc;
				_data.put(clanId, data);
				
				loadAttackerMembers(clanId);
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
	 * Loads the list of attacker members from the database for a specific clan.<br>
	 * It retrieves the {@code object_id} for each member and adds them to the internal data map.<br>
	 * This method handles potential errors by logging a warning message.
	 * @param clanId The unique identifier of the clan to load members for.
	 */
	private void loadAttackerMembers(int clanId)
	{
		try (Connection con = DatabaseFactory.getConnection())
		{
			final ArrayList<Integer> listInstance = _data.get(clanId).players;
			if (listInstance == null)
			{
				LOGGER.warning(getClass().getSimpleName() + ": Tried to load unregistered clan: " + clanId + "[clan Id]");
				return;
			}
			
			final PreparedStatement statement = con.prepareStatement(SQL_LOAD_MEMEBERS);
			statement.setInt(1, clanId);
			final ResultSet rset = statement.executeQuery();
			while (rset.next())
			{
				listInstance.add(rset.getInt("object_id"));
			}
			
			rset.close();
			statement.close();
		}
		catch (Exception e)
		{
			LOGGER.warning(getClass().getSimpleName() + ".loadAttackerMembers()->" + e.getMessage());
		}
	}
	
	/**
	 * Saves the current clan information to the database.<br>
	 * This method updates the hall record with the provided {@code clanId} and {@code flag}.
	 * @param clanId The unique identifier of the clan.
	 * @param flag The specific flag value to be saved.
	 */
	private void saveClan(int clanId, int flag)
	{
		try (Connection con = DatabaseFactory.getConnection())
		{
			final PreparedStatement statement = con.prepareStatement(SQL_SAVE_CLAN);
			statement.setInt(1, _hall.getId());
			statement.setInt(2, flag);
			statement.setInt(3, 0);
			statement.setInt(4, clanId);
			statement.execute();
			statement.close();
		}
		catch (Exception e)
		{
			LOGGER.warning(getClass().getSimpleName() + ".saveClan()->" + e.getMessage());
		}
	}
	
	/**
	 * Saves the NPC data to the database.<br>
	 * This method uses a {@code PreparedStatement} to execute the save query.<br>
	 * It logs a warning if an exception occurs during the process.
	 * @param npc The unique identifier for the NPC.
	 * @param clanId The unique identifier for the clan.
	 */
	private void saveNpc(int npc, int clanId)
	{
		try (Connection con = DatabaseFactory.getConnection())
		{
			final PreparedStatement statement = con.prepareStatement(SQL_SAVE_NPC);
			statement.setInt(1, npc);
			statement.setInt(2, clanId);
			statement.execute();
			statement.close();
		}
		catch (Exception e)
		{
			LOGGER.warning(getClass().getSimpleName() + ".saveNpc()->" + e.getMessage());
		}
	}
	
	/**
	 * Saves a member to the database for a specific hall.<br>
	 * This method updates the attacker records using the provided IDs.
	 * @param clanId The unique identifier of the clan.
	 * @param objectId The unique identifier of the object or member.
	 */
	private void saveMember(int clanId, int objectId)
	{
		try (Connection con = DatabaseFactory.getConnection())
		{
			final PreparedStatement statement = con.prepareStatement(SQL_SAVE_ATTACKER);
			statement.setInt(1, _hall.getId());
			statement.setInt(2, clanId);
			statement.setInt(3, objectId);
			statement.execute();
			statement.close();
		}
		catch (Exception e)
		{
			LOGGER.warning(getClass().getSimpleName() + ".saveMember()->" + e.getMessage());
		}
	}
	
	/**
	 * Clears the database records for a specific hall.<br>
	 * This method removes data from both clan and attacker tables.<br>
	 * It uses the unique ID of the current hall to identify which rows to delete.
	 */
	private void clearTables()
	{
		try (Connection con = DatabaseFactory.getConnection())
		{
			final PreparedStatement stat1 = con.prepareStatement(SQL_CLEAR_CLAN);
			final int hallId = _hall.getId();
			stat1.setInt(1, hallId);
			stat1.execute();
			stat1.close();
			
			final PreparedStatement stat2 = con.prepareStatement(SQL_CLEAR_CLAN_ATTACKERS);
			stat2.setInt(1, hallId);
			stat2.execute();
			stat2.close();
		}
		catch (Exception e)
		{
			LOGGER.warning(getClass().getSimpleName() + ".clearTables()->" + e.getMessage());
		}
	}
	
	protected class ClanData
	{
		int flag = 0;
		int npc = 0;
		ArrayList<Integer> players = new ArrayList<>(18);
		ArrayList<Player> playersInstance = new ArrayList<>(18);
		Npc warrior = null;
		Npc flagInstance = null;
	}
	
	/**
	 * This is the main entry point for the application.<br>
	 * It initializes a new instance of {@code WildBeastReserve}.
	 * @param args The command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new WildBeastReserve();
	}
}
