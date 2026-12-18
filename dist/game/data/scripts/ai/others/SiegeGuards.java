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
package ai.others;

import java.util.List;
import java.util.concurrent.CopyOnWriteArrayList;

import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Playable;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.item.type.WeaponType;
import org.l2jmobius.gameserver.entity.spawns.Spawn;
import org.l2jmobius.gameserver.geoengine.GeoEngine;
import org.l2jmobius.gameserver.managers.CastleManager;
import org.l2jmobius.gameserver.mechanics.events.EventType;
import org.l2jmobius.gameserver.mechanics.events.ListenerRegisterType;
import org.l2jmobius.gameserver.mechanics.events.annotations.RegisterEvent;
import org.l2jmobius.gameserver.mechanics.events.annotations.RegisterType;
import org.l2jmobius.gameserver.mechanics.events.holders.sieges.castle.OnCastleSiegeFinish;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.siege.Castle;
import org.l2jmobius.gameserver.mechanics.skill.Skill;

/**
 * Handles the behavior and logic for guards during siege events.<br>
 * This script manages how these entities interact with {@code Castle} and {@code Fort} mechanics.
 * @author Mobius
 */
public class SiegeGuards extends Script
{
	// @formatter:off
	// NPCs
	private static final int[] CASTLE_GUARDS = 
	{
		35064, 35065, 35066, 35067, 35068, 35069, 35071, 35072, 35079, 35080, 35081, 35082, 35083, 35084, 35085, // Gludio
		35106, 35107, 35108, 35109, 35110, 35111, 35113, 35114, 35121, 35122, 35123,35124, 35125, 35126, 35127, // Dion
		35150, 35151, 35152, 35153, 35155, 35156, 35163, 35164, 35165, 35166, 35167, 35168, 35169, // Giran
		35192, 35193, 35194, 35195, 35197, 35198, 35205, 35206, 35207, 35208, 35209, 35210, 35211, // Oren
		35234, 35239, 35240, 35248, 35249, 35250, 35251, 35252, 35253, 35254, // Aden
		35280, 35281, 35282, 35283, 35284, 35285, 35287, 35288, 35295, 35296, 35297, 35298, 35299, 35300, 35301, // Innadril
		35324, 35325, 35326, 35327, 35328, 35330, 35339, 35340, 35341, 35343, 35350, 35351, // Goddard
		35475, 35477, 35480, 35484, 35486, 35487, 35488, 35489, 35490, // Rune
		35516, 35517, 35518, 35519, 35520, 35522, 35531, 35532, 35533, 35535, 35542, 35543, // Schuttgart
	};
	private static final int[] MERCENARIES =
	{
		35015, 35016, 35017, 35018, 35019, 35025, 35026, 35027, 35028, 35029, 35035, 35036, 35037, 35038, 35039, 35045, 35046, 35047, 35048, 35049, 35055, 35056, 35057, 35058, 35059, 35060, 35061
	};
	private static final int[] STATIONARY_MERCENARIES =
	{
		35010, 35011, 35012, 35013, 35014, 35020, 35021, 35022, 35023, 35024, 35030, 35031, 35032, 35033, 35034, 35040, 35041, 35042, 35043, 35044, 35050, 35051, 35052, 35053, 35054, 35092, 35093, 35094,
		35134, 35135, 35136, 35176, 35177, 35178, 35218, 35219, 35220, 35261, 35262, 35263, 35264, 35265, 35308, 35309, 35310, 35352, 35353, 35354, 35497, 35498, 35499, 35500, 35501, 35544, 35545, 35546
	};
	// @formatter:on
	@SuppressWarnings("unchecked")
	protected static final List<Npc>[] RESIDENCE_GUARD_MAP = new CopyOnWriteArrayList[122];
	protected static final boolean[] RESIDENCE_WORKING = new boolean[122];
	
	/**
	 * Initializes the {@code SiegeGuards} class.<br>
	 * Registers various attack, spawn, and kill IDs for guards and mercenaries.<br>
	 * Schedules periodic aggro check tasks for residences, castles, and forts.
	 */
	public SiegeGuards()
	{
		addAttackId(CASTLE_GUARDS);
		addAttackId(MERCENARIES);
		addAttackId(STATIONARY_MERCENARIES);
		addSpawnId(CASTLE_GUARDS);
		addSpawnId(MERCENARIES);
		addSpawnId(STATIONARY_MERCENARIES);
		addKillId(CASTLE_GUARDS);
		addKillId(MERCENARIES);
		addKillId(STATIONARY_MERCENARIES);
		
		// Start task for unknown residences.
		RESIDENCE_GUARD_MAP[0] = new CopyOnWriteArrayList<>();
		startScriptTimer("AGGRO_CHECK_0", 0, 3000);
		
		// Start tasks for castles.
		for (Castle castle : CastleManager.getInstance().getCastles())
		{
			final int residenceId = castle.getResidenceId();
			RESIDENCE_GUARD_MAP[residenceId] = new CopyOnWriteArrayList<>();
			startScriptTimer("AGGRO_CHECK_" + residenceId, residenceId * 100, 3000);
		}
	}
	
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if (event.startsWith("AGGRO_CHECK_"))
		{
			final int residenceId = Integer.parseInt(event.substring("AGGRO_CHECK_".length()));
			synchronized (RESIDENCE_WORKING)
			{
				if (RESIDENCE_WORKING[residenceId])
				{
					return;
				}
				
				RESIDENCE_WORKING[residenceId] = true;
			}
			
			final List<Npc> guards = RESIDENCE_GUARD_MAP[residenceId];
			for (Npc guard : guards)
			{
				// Should never happen.
				if ((guard == null) || !guard.isAttackable())
				{
					continue;
				}
				
				// Ignore dead guards.
				if (guard.isDead())
				{
					continue;
				}
				
				// Skip if guard is currently attacking.
				if (guard.isInCombat())
				{
					continue;
				}
				
				// Skip if guard has an active target (not dead/invis/invul and is within range).
				final WorldObject target = guard.getTarget();
				final Creature targetCreature = (target != null) && target.isCreature() ? target.asCreature() : null;
				if ((targetCreature != null) && !targetCreature.isDead() && !targetCreature.isInvisible() && !targetCreature.isInvul() && (guard.calculateDistance2D(targetCreature) < guard.getAggroRange()))
				{
					continue;
				}
				
				// Find first valid target within aggro range and start attacking it.
				World.forFirstVisibleObjectInRange(guard, Playable.class, guard.getAggroRange(), nearby ->
				{
					if (nearby.isDead() || nearby.isInvisible() || nearby.isInvul() || !GeoEngine.getInstance().canSeeTarget(guard, nearby))
					{
						return false;
					}
					final Player nearbyPlayer = nearby.asPlayer();
					return !((nearbyPlayer.getSiegeState() == 2) && nearbyPlayer.isRegisteredOnThisSiegeField(guard.getScriptValue()));
				}, nearby -> guard.asAttackable().addDamageHate(nearby, 0, 999));
			}
			
			synchronized (RESIDENCE_WORKING)
			{
				RESIDENCE_WORKING[residenceId] = false;
			}
		}
	}
	
	/**
	 * Handles the logic when a {@code Player} attacks an {@code Npc}.<br>
	 * This method checks if the attacker is in a siege state.<br>
	 * It stops the {@code Npc} from hating the player if they are not registered on the current field.
	 * @param npc The {@code Npc} being attacked.
	 * @param attacker The {@code Player} performing the attack.
	 * @param damage The amount of damage dealt.
	 * @param isSummon Whether the attack was performed by a summon.
	 * @param skill The {@code Skill} used for the attack.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon, Skill skill)
	{
		if ((attacker.getSiegeState() == 2) && !attacker.isRegisteredOnThisSiegeField(npc.getScriptValue()))
		{
			npc.asAttackable().stopHating(attacker);
		}
	}
	
	/**
	 * This method is called when an {@code Npc} is killed by a {@code Player}.<br>
	 * It handles logic related to removing the NPC from specific residence maps.
	 * @param npc The {@code Npc} that was killed.
	 * @param killer The {@code Player} who performed the kill.
	 * @param isSummon Indicates if the NPC was a summon.
	 */
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		final int residenceId = npc.getScriptValue();
		if (residenceId == 0)
		{
			RESIDENCE_GUARD_MAP[0].remove(npc);
		}
	}
	
	/**
	 * This method is called when an {@code Npc} spawns.<br>
	 * It configures the movement and immobilization status of the NPC.<br>
	 * It also assigns the NPC to a specific residence guard list based on its location.
	 * @param npc The {@code Npc} instance that was just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		npc.setRandomWalking(false);
		final WeaponType baseAttackType = npc.getTemplate().getBaseAttackType();
		if ((baseAttackType != WeaponType.SWORD) && (baseAttackType != WeaponType.POLE))
		{
			npc.setImmobilized(true);
		}
		
		final Castle castle = npc.getCastle();
		final int residenceId = castle != null ? castle.getResidenceId() : 0;
		npc.setScriptValue(residenceId);
		final List<Npc> guardList = RESIDENCE_GUARD_MAP[residenceId];
		if ((residenceId > 0) && (guardList != null))
		{
			if (!guardList.contains(npc))
			{
				guardList.add(npc);
			}
		}
		else // Residence id not found.
		{
			RESIDENCE_GUARD_MAP[0].add(npc);
		}
	}
	
	/**
	 * Handles the logic after a castle siege has ended.<br>
	 * This method stops the respawn of residence guards and removes them from the world.<br>
	 * It clears the guard list for the specific residence associated with the castle.
	 * @param event The {@code OnCastleSiegeFinish} event containing the siege data.
	 */
	@RegisterEvent(EventType.ON_CASTLE_SIEGE_FINISH)
	@RegisterType(ListenerRegisterType.GLOBAL)
	public void onCastleSiegeFinish(OnCastleSiegeFinish event)
	{
		final Castle castle = event.getSiege().getCastle();
		final int residenceId = castle != null ? castle.getResidenceId() : 0;
		final List<Npc> guardList = RESIDENCE_GUARD_MAP[residenceId];
		if (guardList == null)
		{
			return;
		}
		
		for (Npc guard : guardList)
		{
			final Spawn spawn = guard.getSpawn();
			if (spawn != null)
			{
				spawn.stopRespawn();
			}
			
			if (guard.isSpawned())
			{
				guard.deleteMe();
			}
		}
		
		guardList.clear();
	}
	
	/**
	 * This is the main entry point for the {@code SiegeGuards} class.<br>
	 * It initializes a new instance of {@code SiegeGuards}.
	 * @param args The command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new SiegeGuards();
	}
}
