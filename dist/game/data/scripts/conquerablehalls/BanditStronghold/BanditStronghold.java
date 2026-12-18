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
package conquerablehalls.BanditStronghold;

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
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.siege.SiegeClan;
import org.l2jmobius.gameserver.mechanics.siege.SiegeClanType;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.ClanHallSiegeEngine;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.SiegeStatus;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;
import org.l2jmobius.gameserver.network.serverpackets.SystemMessage;

/**
 * This class handles the siege logic for the {@code BanditStronghold} clan hall.<br>
 * It manages the specific mechanics, NPC spawning, and progression for this conquerable area.
 * @author LordWinter, Mobius
 */
public class BanditStronghold extends ClanHallSiegeEngine
{
	private static final String SQL_LOAD_ATTACKERS = "SELECT * FROM siegable_hall_flagwar_attackers WHERE hall_id = ?";
	private static final String SQL_SAVE_ATTACKER = "INSERT INTO siegable_hall_flagwar_attackers_members VALUES (?,?,?)";
	private static final String SQL_LOAD_MEMEBERS = "SELECT object_id FROM siegable_hall_flagwar_attackers_members WHERE clan_id = ?";
	private static final String SQL_SAVE_CLAN = "INSERT INTO siegable_hall_flagwar_attackers VALUES(?,?,?,?)";
	private static final String SQL_SAVE_NPC = "UPDATE siegable_hall_flagwar_attackers SET npc = ? WHERE clan_id = ?";
	private static final String SQL_CLEAR_CLAN = "DELETE FROM siegable_hall_flagwar_attackers WHERE hall_id = ?";
	private static final String SQL_CLEAR_CLAN_ATTACKERS = "DELETE FROM siegable_hall_flagwar_attackers_members WHERE hall_id = ?";
	
	private static final int ROYAL_FLAG = 35422;
	private static final int FLAG_RED = 35423;
	
	private static final int ALLY_1 = 35428;
	private static final int ALLY_2 = 35429;
	private static final int ALLY_3 = 35430;
	private static final int ALLY_4 = 35431;
	private static final int ALLY_5 = 35432;
	
	private static final int TELEPORT_1 = 35560;
	
	private static final int MESSENGER = 35437;
	
	protected static final int[] OUTTER_DOORS_TO_OPEN =
	{
		22170001,
		22170002
	};
	protected static final int[] INNER_DOORS_TO_OPEN =
	{
		22170003,
		22170004
	};
	private static final Location[] FLAG_COORDS =
	{
		new Location(83699, -17468, -1774, 19048),
		new Location(82053, -17060, -1784, 5432),
		new Location(82142, -15528, -1799, 58792),
		new Location(83544, -15266, -1770, 44976),
		new Location(84609, -16041, -1769, 35816),
		new Location(81981, -15708, -1858, 60392),
		new Location(84375, -17060, -1860, 27712)
	};
	
	private static final ResidenceHallTeleportZone[] TELE_ZONES = new ResidenceHallTeleportZone[6];
	static
	{
		final Collection<ResidenceHallTeleportZone> zoneList = ZoneManager.getInstance().getAllZones(ResidenceHallTeleportZone.class);
		for (ResidenceHallTeleportZone teleZone : zoneList)
		{
			if (teleZone.getResidenceId() != BANDIT_STRONGHOLD)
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
	
	private static final int QUEST_REWARD = 5009;
	private static final int TARLK_AMULET = 4332;
	
	private static final Location CENTER = new Location(82882, -16280, -1894, 0);
	
	protected static final Map<Integer, ClanData> _data = new HashMap<>();
	private Clan _winner;
	private boolean _firstPhase;
	
	/**
	 * Initializes the {@code BanditStronghold} instance.<br>
	 * This constructor sets up required NPCs and interaction IDs.<br>
	 * It also identifies the current winner from the {@code ClanTable}.
	 */
	public BanditStronghold()
	{
		super(BANDIT_STRONGHOLD);
		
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
	 * Handles various events triggered by players interacting with the Bandit Stronghold.<br>
	 * It processes registration, member management, and information viewing for clans.<br>
	 * The method returns the appropriate HTML text based on the event type and player status.
	 * @param event The name of the event to process.
	 * @param npc The {@code Npc} object involved in the interaction.
	 * @param player The {@code Player} who triggered the event.
	 * @return A {@code String} containing the HTML content to display.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		String htmltext = event;
		final Clan clan = player.getClan();
		
		// The owner clan stands on the roster for the whole registration, it registers its defenders and picks its NPC like the challengers.
		if ((clan != null) && _hall.isRegistering() && (clan.getId() == _hall.getOwnerId()) && !_data.containsKey(clan.getId()) && (event.startsWith("RegisterMember") || event.startsWith("Select_NPC")))
		{
			registerClan(clan);
		}
		
		if (event.startsWith("Register "))
		{
			// Registration stays open through the tryout hour before the battle.
			if (!_hall.isRegistering() && !_hall.isWaitingBattle())
			{
				if (_hall.isInSiege())
				{
					htmltext = "35437-02.htm";
				}
				else
				{
					sendRegistrationPageDate(player);
					return null;
				}
			}
			else if ((clan == null) || !player.isClanLeader())
			{
				htmltext = "35437-03.htm";
			}
			else if (getChallengerCount() >= 5)
			{
				htmltext = "35437-04.htm";
			}
			else if (CHSiegeManager.getInstance().isClanBusy(clan, _hall))
			{
				player.sendPacket(SystemMessageId.YOUR_APPLICATION_HAS_BEEN_DENIED_BECAUSE_YOU_HAVE_ALREADY_SUBMITTED_A_REQUEST_FOR_ANOTHER_SIEGE_BATTLE);
				return null;
			}
			else if (checkIsAttacker(clan))
			{
				htmltext = "35437-05.htm";
			}
			else if (_hall.getOwnerId() == clan.getId())
			{
				htmltext = "35437-06.htm";
			}
			else
			{
				final String[] arg = event.split(" ");
				if (arg.length >= 2)
				{
					if (arg[1].equals("wQuest"))
					{
						// The trophy only counts for the battle its quest was taken for.
						final QuestState qs = player.getQuestState("Q00504_CompetitionForTheBanditStronghold");
						if ((qs != null) && qs.isCond(3) && String.valueOf(_hall.getNextSiegeTime()).equals(qs.get("siege")) && player.destroyItemByItemId(ItemProcessType.QUEST, QUEST_REWARD, 1, player, true))
						{
							qs.exitQuest(true);
							registerClan(clan);
							htmltext = getFlagHtml(_data.get(clan.getId()).flag);
						}
						else
						{
							htmltext = "35437-07.htm";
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
							htmltext = "35437-08.htm";
						}
					}
				}
			}
		}
		else if (event.startsWith("Select_NPC"))
		{
			if ((clan == null) || !player.isClanLeader())
			{
				htmltext = "35437-09.htm";
			}
			else if (!_data.containsKey(clan.getId()))
			{
				htmltext = "35437-10.htm";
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
				htmltext = "35437-10.htm";
			}
			else if ((cd = _data.get(clan.getId())) == null)
			{
				htmltext = "35437-03.htm";
			}
			else if (cd.npc == 0)
			{
				htmltext = "35437-11.htm";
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
				htmltext = "35437-10.htm";
			}
			else if (!_hall.isRegistering() && !_hall.isWaitingBattle())
			{
				htmltext = "35437-02.htm";
			}
			else if (!_data.containsKey(clan.getId()))
			{
				htmltext = "35437-03.htm";
			}
			else if (_data.get(clan.getId()).players.size() >= 18)
			{
				htmltext = "35437-12.htm";
			}
			else
			{
				final ClanData data = _data.get(clan.getId());
				final Integer objectId = player.getObjectId();
				// The leader is listed on clan registration, nobody is stored twice.
				if (!data.players.contains(objectId))
				{
					data.players.add(objectId);
					saveMember(clan.getId(), objectId);
				}
				
				if (data.npc == 0)
				{
					htmltext = "35437-11.htm";
				}
				else
				{
					htmltext = "35437-05.htm";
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
			
			htmltext = HtmCache.getInstance().getHtm(player, "data/scripts/conquerablehalls/BanditStronghold/35437-13.htm");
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
				for (int c = i; c < 5; c++)
				{
					htmltext = htmltext.replaceAll("%clan" + c + "%", "Empty pos.");
					htmltext = htmltext.replaceAll("%clanMem" + c + "%", String.valueOf(0));
				}
			}
		}
		else if (event.startsWith("CheckQuest"))
		{
			if ((clan == null) || (clan.getLevel() < 4))
			{
				htmltext = "35437-22.htm";
			}
			else if (!player.isClanLeader())
			{
				htmltext = "35437-23.htm";
			}
			else if ((clan.getHideoutId() > 0) || (clan.getCastleId() > 0))
			{
				htmltext = "35437-24.htm";
			}
			else if (!_hall.isWaitingBattle())
			{
				sendRegistrationPageDate(player);
				return null;
			}
			else if (player.getInventory().getItemByItemId(QUEST_REWARD) != null)
			{
				htmltext = "35437-25.htm";
			}
			else
			{
				if (player.getInventory().getInventoryItemCount(TARLK_AMULET, -1) >= 30)
				{
					htmltext = "35437-21a.htm";
				}
				else
				{
					htmltext = "35437-21.htm";
				}
			}
		}
		
		return htmltext;
	}
	
	/**
	 * Handles the dialogue for a player's first interaction with an {@code Npc}.<br>
	 * It checks if the {@code Player} is an attacker to determine which message to send.<br>
	 * If the {@code Npc} is a messenger, it displays information about the hall owner.<br>
	 * Otherwise, it handles teleportation tasks and returns the appropriate HTML file.
	 * @param npc The {@code Npc} that the player is talking to.
	 * @param player The {@code Player} who initiated the conversation.
	 * @return A {@code String} representing the path to the HTML message file.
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
				html.setFile(player, "data/scripts/conquerablehalls/BanditStronghold/35437-00.htm");
				html.replace("%clanName%", clan == null ? "no owner" : clan.getName());
				player.sendPacket(html);
			}
			else
			{
				return "35437-01.htm";
			}
		}
		else
		{
			final int index = npcId - TELEPORT_1;
			if ((index == 0) && _firstPhase)
			{
				return "35560-00.htm";
			}
			
			TELE_ZONES[index].checkTeleportTask();
			return "35560-01.htm";
		}
		
		return "";
	}
	
	/**
	 * This method is called when an {@code Npc} is killed during a siege.<br>
	 * It updates the progress of the current mission based on the kill.<br>
	 * It handles transitions between different phases of the siege event.
	 * @param npc The {@code Npc} that was killed.
	 * @param killer The {@code Player} who performed the kill.
	 * @param isSummon Whether the {@code Npc} was a summoned entity.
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
	 * It sets the AI intention of the {@code Npc} to move toward the center.
	 * @param npc The {@code Npc} that has just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		npc.getAI().setIntentionMoveTo(CENTER);
	}
	
	/**
	 * Retrieves the winning clan of the siege.<br>
	 * This method returns the {@code Clan} object that won the event.
	 * @return the winning {@code Clan} object.
	 */
	@Override
	public Clan getWinner()
	{
		return _winner;
	}
	
	/**
	 * Prepares the hall for a new siege event.<br>
	 * It registers the current owner and banishes all foreign players.<br>
	 * A system message is broadcast to all online players.<br>
	 * The siege status is updated and a task is scheduled to start the battle.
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
	 * Starts the siege process for the stronghold.<br>
	 * This method checks if there are enough attackers to proceed.<br>
	 * It opens the outer doors and teleports the owner's members to the spawn location.<br>
	 * A scheduled task is created to close the doors and banish non-participants after 300 seconds.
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
	 * This method initializes the siege event for all participating clans.<br>
	 * It triggers the spawning of NPCs and populates player lists.<br>
	 * If an error occurs during initialization, it calls {@code endSiege()}.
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
	 * This method clears the hideout ID for the owner's clan if one exists.<br>
	 * It also releases the hall resources and calls the superclass {@code endSiege} method.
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
	 * It removes all participants from the current data set.<br>
	 * The owner of the hall is removed without teleporting.<br>
	 * All other participants are removed and teleported away.<br>
	 * Finally, it clears all internal tables.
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
	 * The owner receives the first primary spawn point.<br>
	 * Challengers receive a spawn based on their assigned flag.
	 * @param player The {@code Player} requesting the spawn location.
	 * @return The {@code Location} where the player should spawn, or {@code null} if no valid location is found.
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
	 * Checks if a player is allowed to plant a flag.<br>
	 * This method currently always returns {@code false}.
	 * @return {@code true} if the player can plant a flag, otherwise {@code false}.
	 */
	@Override
	public boolean canPlantFlag()
	{
		return false;
	}
	
	/**
	 * Checks if the door can be attacked automatically.<br>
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
	 * This method handles the placement of entities based on the current siege phase.<br>
	 * It also configures respawn delays and updates the AI ally list.
	 * @param clanId The unique identifier for the clan.
	 * @param data The {@code ClanData} object containing spawn information.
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
	 * This method initializes the {@code SiegeClan} object and updates the internal data maps.<br>
	 * It also saves the clan flag and leader member to the database.
	 * @param clan The {@code Clan} object to register.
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
	 * This method removes the last spawned instances and disables respawns for both the flag and the warrior.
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
	 * Removes a participant from the stronghold data.<br>
	 * This method cleans up spawns and clears player lists.<br>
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
	 * Checks if the player is allowed to pay for registration.<br>
	 * This method currently always returns {@code true}.
	 * @return {@code true} if the player can pay, {@code false} otherwise.
	 */
	public boolean canPayRegistration()
	{
		return true;
	}
	
	/**
	 * Sends the registration page data to the player.<br>
	 * This method displays the next siege date in an HTML message.<br>
	 * It replaces a placeholder with the actual time from the hall object.
	 * @param player The {@code Player} who will receive the message.
	 */
	private void sendRegistrationPageDate(Player player)
	{
		final NpcHtmlMessage msg = new NpcHtmlMessage(5);
		msg.setFile(player, "data/scripts/conquerablehalls/BanditStronghold/35437-14.htm");
		msg.replace("%nextSiege%", _hall.getSiegeDate().getTime().toString());
		player.sendPacket(msg);
	}
	
	/**
	 * Retrieves the HTML filename associated with a specific flag.<br>
	 * This method maps an integer {@code flag} to its corresponding web page.
	 * @param flag The unique identifier for the flag.
	 * @return The name of the HTML file as a {@code String}.
	 */
	public String getFlagHtml(int flag)
	{
		String result = "35437-14a.htm";
		switch (flag)
		{
			case 35423:
			{
				result = "35437-15.htm";
				break;
			}
			case 35424:
			{
				result = "35437-16.htm";
				break;
			}
			case 35425:
			{
				result = "35437-17.htm";
				break;
			}
			case 35426:
			{
				result = "35437-18.htm";
				break;
			}
			case 35427:
			{
				result = "35437-19.htm";
				break;
			}
		}
		
		return result;
	}
	
	/**
	 * Retrieves the HTML file path for a specific ally.<br>
	 * This method maps an ally ID to its corresponding web resource.
	 * @param ally The unique identifier of the ally.
	 * @return A {@code String} containing the filename or {@code null}.
	 */
	public String getAllyHtml(int ally)
	{
		String result = null;
		switch (ally)
		{
			case 35428:
			{
				result = "35437-15a.htm";
				break;
			}
			case 35429:
			{
				result = "35437-16a.htm";
				break;
			}
			case 35430:
			{
				result = "35437-17a.htm";
				break;
			}
			case 35431:
			{
				result = "35437-18a.htm";
				break;
			}
			case 35432:
			{
				result = "35437-19a.htm";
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
	 * It retrieves all object IDs associated with the provided {@code clanId}.<br>
	 * The results are added to the existing player list in the internal data map.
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
	 * This method updates the hall record with the provided {@code clanId} and {@code flag}.<br>
	 * It handles the database connection and executes the update query.<br>
	 * If an error occurs, it logs a warning message.
	 * @param clanId The unique identifier of the clan to save.
	 * @param flag The specific flag value associated with the clan.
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
	 * @param npc The unique identifier for the {@code Npc}.
	 * @param clanId The unique identifier for the {@code Clan}.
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
	 * It initializes a new instance of {@code BanditStronghold}.
	 * @param args The command line arguments.
	 */
	public static void main(String[] args)
	{
		new BanditStronghold();
	}
}
