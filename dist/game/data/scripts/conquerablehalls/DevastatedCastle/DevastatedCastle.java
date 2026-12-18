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
package conquerablehalls.DevastatedCastle;

import java.util.Collections;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

import org.l2jmobius.gameserver.data.sql.ClanTable;
import org.l2jmobius.gameserver.data.xml.SkillData;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.clan.Clan;
import org.l2jmobius.gameserver.mechanics.siege.clanhalls.ClanHallSiegeEngine;
import org.l2jmobius.gameserver.network.enums.ChatType;

/**
 * This class handles the siege logic for the {@code DevastatedCastle} clan hall.<br>
 * It manages the mechanics and progression of the siege event.
 * @author BiggBoss, Mobius
 */
public class DevastatedCastle extends ClanHallSiegeEngine
{
	private static final int GUSTAV = 35410;
	private static final int MIKHAIL = 35409;
	private static final int DIETRICH = 35408;
	
	private final Map<Integer, Integer> _damageToGustav = new ConcurrentHashMap<>();
	
	/**
	 * Initializes the {@code DevastatedCastle} siege engine.<br>
	 * It sets up the required NPC IDs for spawning and attacking.<br>
	 * This constructor prepares the internal state of the siege.
	 */
	private DevastatedCastle()
	{
		super(DEVASTATED_CASTLE);
		addKillId(GUSTAV);
		addSpawnId(MIKHAIL, DIETRICH);
		addAttackId(GUSTAV);
	}
	
	/**
	 * This method is called when a new siege begins.<br>
	 * It clears the {@code _damageToGustav} map to reset progress.<br>
	 * It then calls the superclass {@code onSiegeStarts} method.
	 */
	@Override
	public void onSiegeStarts()
	{
		_damageToGustav.clear();
		
		// The castle becomes a battleground, everyone inside is moved out.
		_hall.banishForeigners();
		super.onSiegeStarts();
	}
	
	/**
	 * This method is called when an {@code Npc} spawns.<br>
	 * It triggers specific dialogue for certain NPCs based on their IDs.
	 * @param npc The {@code Npc} instance that was just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		final int npcId = npc.getId();
		if (npcId == MIKHAIL)
		{
			npc.broadcastSay(ChatType.NPC_SHOUT, "Glory to Aden, the Kingdom of the Lion! Glory to Sir Gustav, our immortal lord!");
		}
		else if (npcId == DIETRICH)
		{
			npc.broadcastSay(ChatType.NPC_SHOUT, "Soldiers of Gustav, go forth and destroy the invaders!");
		}
	}
	
	/**
	 * Handles the logic when an {@code Npc} is attacked by a {@code Player}.<br>
	 * It updates damage totals for valid clans during a siege.<br>
	 * It also triggers special NPC behavior if health is low.
	 * @param npc The {@code Npc} being attacked.
	 * @param attacker The {@code Player} performing the attack.
	 * @param damage The amount of damage dealt.
	 * @param isSummon Whether the attack was performed by a summon.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		if (!_hall.isInSiege())
		{
			return;
		}
		
		final Clan clan = attacker.getClan();
		if ((clan != null) && checkIsAttacker(clan))
		{
			_damageToGustav.merge(clan.getId(), damage, Integer::sum);
		}
		
		synchronized (this)
		{
			if (!npc.isCastingNow() && (npc.getCurrentHp() < (npc.getMaxHp() / 12)))
			{
				npc.broadcastSay(ChatType.NPC_GENERAL, "This is unbelievable! Have I really been defeated? I shall return and take your head!");
				npc.getAI().setIntentionCast(SkillData.getInstance().getSkill(4235, 1), npc);
			}
		}
	}
	
	/**
	 * This method is called when an {@code Npc} is killed.<br>
	 * It checks if the siege is currently active.<br>
	 * If active, it marks the mission as finished and ends the siege.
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
		cancelSiegeTask();
		endSiege();
	}
	
	/**
	 * Registration closes two hours before the battle.
	 * @return how long before the battle registration closes, in milliseconds
	 */
	@Override
	protected long getRegistrationLeadTime()
	{
		return 7200000;
	}
	
	/**
	 * Determines the winning clan for the siege.<br>
	 * It identifies the clan that dealt the most damage to {@code GUSTAV}.<br>
	 * Returns {@code null} if no damage has been recorded yet.
	 * @return The {@code Clan} object of the winner, or {@code null} if no data exists.
	 */
	@Override
	public Clan getWinner()
	{
		if (_damageToGustav.isEmpty())
		{
			return null;
		}
		
		final int clanId = Collections.max(_damageToGustav.entrySet(), Map.Entry.comparingByValue()).getKey();
		return ClanTable.getInstance().getClan(clanId);
	}
	
	/**
	 * This is the main entry point for the {@code DevastatedCastle} class.<br>
	 * It initializes a new instance of the siege engine.
	 * @param args Command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new DevastatedCastle();
	}
}
