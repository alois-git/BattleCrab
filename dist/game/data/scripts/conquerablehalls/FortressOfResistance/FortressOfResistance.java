/*
 * This file is part of the L2J Mobius project.
 * 
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 * 
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU
 * General Public License for more details.
 * 
 * You should have received a copy of the GNU General Public License
 * along with this program. If not, see <http://www.gnu.org/licenses/>.
 */
package conquerablehalls.FortressOfResistance;

import java.util.HashMap;
import java.util.Map;
import java.util.Map.Entry;

import org.l2jmobius.commons.time.TimeUtil;
import org.l2jmobius.gameserver.cache.HtmCache;
import org.l2jmobius.gameserver.data.sql.ClanTable;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.clan.Clan;
import org.l2jmobius.gameserver.entity.spawns.Spawn;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.ClanHallSiegeEngine;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;

/**
 * This class handles the logic for the Fortress of Resistance clan hall siege.<br>
 * It manages the mechanics and events associated with this specific conquerable hall.
 * @author BiggBoss
 */
public class FortressOfResistance extends ClanHallSiegeEngine
{
	private static final int MESSENGER = 35382;
	private static final int BLOODY_LORD_NURKA = 35375;
	
	private final Location[] NURKA_COORDS =
	{
		new Location(45109, 112124, -1900), // 30%
		new Location(47653, 110816, -2110), // 40%
		new Location(47247, 109396, -2000), // 30%
	};
	
	private Spawn _nurka;
	private final Map<Integer, Long> _damageToNurka = new HashMap<>();
	private NpcHtmlMessage _messengerMsg;
	
	/**
	 * Private constructor for the {@code FortressOfResistance} class.<br>
	 * It initializes the siege engine settings and sets up the initial spawns.<br>
	 * This method handles the setup for the messenger and the Bloody Lord Nurka NPC.
	 */
	private FortressOfResistance()
	{
		super(FORTRESS_RESSISTANCE);
		addFirstTalkId(MESSENGER);
		addKillId(BLOODY_LORD_NURKA);
		addAttackId(BLOODY_LORD_NURKA);
		buildMessengerMessage();
		
		try
		{
			_nurka = new Spawn(BLOODY_LORD_NURKA);
			_nurka.setAmount(1);
			_nurka.setRespawnDelay(10800);
// 			@formatter:off
// 			int chance = getRandom(100) + 1;
// 			if (chance <= 30)
// 			{
// 				coords = NURKA_COORDS[0];
// 			}
// 			else if ((chance > 30) && (chance <= 70))
// 			{
// 				coords = NURKA_COORDS[1];
// 			}
// 			else
// 			{
// 				coords = NURKA_COORDS[2];
// 			}
// 			@formatter:on
			_nurka.setLocation(NURKA_COORDS[0]);
		}
		catch (Exception e)
		{
			LOGGER.warning(getName() + ": Could not set the Bloody Lord Nurka spawn " + e);
		}
	}
	
	/**
	 * Constructs the {@code NpcHtmlMessage} for the messenger.<br>
	 * It retrieves the HTML content from the {@code HtmCache}.<br>
	 * The message replaces the {@code %nextSiege%} placeholder with a formatted date.
	 */
	private void buildMessengerMessage()
	{
		final String html = HtmCache.getInstance().getHtm(null, "data/scripts/conquerablehalls/FortressOfResistance/partisan_ordery_brakel001.htm");
		if (html != null)
		{
			// FIXME: We don't have an object id to put in here :(
			_messengerMsg = new NpcHtmlMessage();
			_messengerMsg.setHtml(html);
			_messengerMsg.replace("%nextSiege%", TimeUtil.formatDate(_hall.getSiegeDate().getTime(), "yyyy-MM-dd HH:mm:ss"));
		}
	}
	
	/**
	 * Handles the interaction when a {@code Player} talks to an {@code Npc} for the first time.<br>
	 * This method sends a specific message packet to the player.
	 * @param npc The {@code Npc} that was interacted with.
	 * @param player The {@code Player} who initiated the conversation.
	 * @return Always returns {@code null}.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		player.sendPacket(_messengerMsg);
		return null;
	}
	
	/**
	 * Handles the logic when a player attacks an {@code Npc}.<br>
	 * This method updates the total damage dealt by a clan during a siege.<br>
	 * It only processes damage if the current siege is active.
	 * @param npc The {@code Npc} being attacked.
	 * @param player The {@code Player} performing the attack.
	 * @param damage The amount of damage dealt in this instance.
	 * @param isSummon Indicates if the attack was performed by a summon.
	 */
	@Override
	public void onAttack(Npc npc, Player player, int damage, boolean isSummon)
	{
		if (!_hall.isInSiege())
		{
			return;
		}
		
		final int clanId = player.getClanId();
		if (clanId > 0)
		{
			final long clanDmg = (_damageToNurka.containsKey(clanId)) ? _damageToNurka.get(clanId) + damage : damage;
			_damageToNurka.put(clanId, clanDmg);
		}
	}
	
	/**
	 * Handles the logic when an {@code Npc} is killed during a siege.<br>
	 * This method checks if the siege is active before proceeding.<br>
	 * It marks the mission as accomplished and removes the target.<br>
	 * Finally, it stops respawns and ends the current siege.
	 * @param npc The {@code Npc} that was killed.
	 * @param killer The {@code Player} who dealt the killing blow.
	 * @param isSummon Indicates if the kill was performed by a summon.
	 */
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		if (!_hall.isInSiege())
		{
			return;
		}
		
		_missionAccomplished = true;
		
		synchronized (this)
		{
			npc.getSpawn().stopRespawn();
			npc.deleteMe();
			cancelSiegeTask();
			endSiege();
		}
	}
	
	/**
	 * Identifies the winning clan based on total damage dealt.<br>
	 * This method finds the clan with the highest damage value in {@code _damageToNurka}.<br>
	 * It returns the corresponding {@code Clan} object from the database.
	 * @return The {@code Clan} that won the siege, or {@code null} if no winner is found.
	 */
	@Override
	public Clan getWinner()
	{
		int winnerId = 0;
		long counter = 0;
		for (Entry<Integer, Long> e : _damageToNurka.entrySet())
		{
			final long dam = e.getValue();
			if (dam > counter)
			{
				winnerId = e.getKey();
				counter = dam;
			}
		}
		
		return ClanTable.getInstance().getClan(winnerId);
	}
	
	/**
	 * This method is called when a new siege begins.<br>
	 * It initializes the {@code _nurka} spawn object.
	 */
	@Override
	public void onSiegeStarts()
	{
		_nurka.init();
	}
	
	/**
	 * This method is called when the siege event finishes.<br>
	 * It triggers the final logic for ending the siege.<br>
	 * It also builds the messenger message to notify players.
	 */
	@Override
	public void onSiegeEnds()
	{
		buildMessengerMessage();
	}
	
	/**
	 * This is the main entry point for the {@code FortressOfResistance} class.<br>
	 * It initializes a new instance of the siege engine.
	 * @param args The command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new FortressOfResistance();
	}
}
