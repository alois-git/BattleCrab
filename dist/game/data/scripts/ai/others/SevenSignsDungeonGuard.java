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

import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.zone.ZoneId;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.sevensigns.SevenSigns;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * Catacomb and Necropolis monsters spawned with the SSQLoserTeleport parameter move players without access rights to the SSQTelPos location.<br>
 * During the competition period only cabal members may stay, during the seal effective period only the cabal owning the seal, or any cabal member while nobody owns it.<br>
 * The check runs when the monster sees, is attacked by or sees a skill from a player or a summon, the summon owner is the one moved.
 * @author Mobius
 */
public class SevenSignsDungeonGuard extends Script
{
	private static final int[] NPCS =
	{
		21139, // Catacomb Barbed Bat
		21140, // Catacomb Wisp
		21141, // Catacomb Serpent
		21142, // Grave Keeper Spartoi
		21143, // Catacomb Scavenger Bat
		21144, // Catacomb Shadow
		21145, // Catacomb Stakato Soldier
		21146, // Grave Keeper Dark Horror
		21147, // Catacomb Gargoyle
		21148, // Catacomb Liviona
		21149, // Decayed Ancient Pikeman
		21150, // Decayed Ancient Soldier
		21151, // Decayed Ancient Knight
		21152, // Purgatory Wisp
		21153, // Purgatory Serpent
		21154, // Hell Keeper Medusa
		21155, // Purgatory Conjurer
		21156, // Purgatory Shadow
		21157, // Purgatory Tarantula
		21158, // Hell Keeper Crimson Doll
		21159, // Purgatory Gargoyle
		21160, // Purgatory Liviona
		21161, // Lesser Ancient Soldier
		21162, // Lesser Ancient Scout
		21163, // Lesser Ancient Shaman
		21164, // Guardian Spirit of Ancient Holy Ground
		21165, // Lesser Ancient Warrior
		21166, // Lith Scout
		21167, // Lith Witch
		21168, // Lith Warrior
		21169, // Lith Guard
		21170, // Lith Medium
		21171, // Lith Overlord
		21172, // Lith Patrolman
		21173, // Lith Shaman
		21174, // Lith Commander
		21175, // Lilim Butcher
		21176, // Lilim Magus
		21177, // Lilim Knight-Errant
		21178, // Lilim Marauder
		21179, // Lilim Seer
		21180, // Lilim Knight
		21181, // Lilim Assassin
		21182, // Lilim Soldier
		21183, // Lilim Knight Commander
		21184, // Lilim Slayer
		21185, // Lilim Great Magus
		21186, // Lilim Guard Knight
		21187, // Gigant Slave
		21188, // Gigant Acolyte
		21189, // Gigant Overseer
		21190, // Gigant Footman
		21191, // Gigant Cleric
		21192, // Gigant Officer
		21193, // Gigant Raider
		21194, // Gigant Confessor
		21195, // Gigant Commander
		21196, // Nephilim Sentinel
		21197, // Nephilim Priest
		21198, // Nephilim Swordsman
		21199, // Nephilim Guard
		21200, // Nephilim Bishop
		21201, // Nephilim Centurion
		21202, // Nephilim Scout
		21203, // Nephilim Archbishop
		21204, // Nephilim Praetorian
		21205, // Nephilim Royal Guard
		21206, // Nephilim Cardinal
		21207, // Nephilim Commander
		21208, // Hallowed Watchman
		21209, // Hallowed Seer
		21210, // Vault Guardian
		21211, // Vault Seer
		21213, // Hallowed Monk
		21214, // Vault Sentinel
		21215, // Vault Monk
		21217, // Hallowed Priest
		21218, // Vault Overlord
		21219, // Vault Priest
		21221, // Sepulcher Inquisitor
		21222, // Sepulcher Archon
		21223, // Sepulcher Inquisitor
		21224, // Sepulcher Guardian
		21225, // Sepulcher Sage
		21226, // Sepulcher Guardian
		21227, // Sepulcher Sage
		21228, // Sepulcher Guard
		21229, // Sepulcher Preacher
		21230, // Sepulcher Guard
		21231, // Sepulcher Preacher
		21236, // Barrow Sentinel
		21237, // Barrow Monk
		21238, // Grave Sentinel
		21239, // Grave Monk
		21240, // Barrow Overlord
		21241, // Barrow Priest
		21242, // Grave Overlord
		21243, // Grave Priest
		21244, // Crypt Archon
		21245, // Crypt Inquisitor
		21246, // Tomb Archon
		21247, // Tomb Inquisitor
		21248, // Crypt Guardian
		21249, // Crypt Sage
		21250, // Tomb Guardian
		21251, // Tomb Sage
		21252, // Crypt Guard
		21253, // Crypt Preacher
		21254, // Tomb Guard
		21255, // Tomb Preacher
	};
	
	private SevenSignsDungeonGuard()
	{
		addAttackId(NPCS);
		addCreatureSeeId(NPCS);
		addSkillSeeId(NPCS);
	}
	
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		checkAccess(npc, attacker);
	}
	
	@Override
	public void onSkillSee(Npc npc, Player caster, Skill skill, List<WorldObject> targets, boolean isSummon)
	{
		checkAccess(npc, caster);
	}
	
	@Override
	public void onCreatureSee(Npc npc, Creature creature)
	{
		if (creature.isPlayable())
		{
			checkAccess(npc, creature.asPlayer());
		}
	}
	
	private void checkAccess(Npc npc, Player player)
	{
		if ((player == null) || player.isGM() || npc.isInsideZone(ZoneId.PEACE))
		{
			return;
		}
		
		// Monsters spawned without the parameter, such as by a GM, do not guard a dungeon.
		final StatSet parameters = npc.getParameters();
		final int seal = parameters.getInt("SSQLoserTeleport", 0);
		if (seal == 0)
		{
			return;
		}
		
		final SevenSigns sevenSigns = SevenSigns.getInstance();
		final int playerCabal = sevenSigns.getPlayerCabal(player.getObjectId());
		if (sevenSigns.isSealValidationPeriod())
		{
			final int sealOwner = sevenSigns.getSealOwner(seal);
			if ((sealOwner == SevenSigns.CABAL_NULL) ? (playerCabal != SevenSigns.CABAL_NULL) : (playerCabal == sealOwner))
			{
				return;
			}
		}
		else if (!sevenSigns.isCompetitionPeriod() || (playerCabal != SevenSigns.CABAL_NULL))
		{
			return;
		}
		
		if (npc.isAttackable())
		{
			npc.asAttackable().stopHating(player);
		}
		
		player.teleToLocation(parameters.getInt("SSQTelPosX"), parameters.getInt("SSQTelPosY"), parameters.getInt("SSQTelPosZ"));
	}
	
	public static void main(String[] args)
	{
		new SevenSignsDungeonGuard();
	}
}
