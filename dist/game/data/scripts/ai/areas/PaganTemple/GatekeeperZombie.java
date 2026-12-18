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
package ai.areas.PaganTemple;

import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.groups.Party;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * Handles the Gatekeeper Zombies at the gate of the Pagan Temple.<br>
 * A player below level 73 without a Pagan's Mark is sent back to Rune Township when a zombie sees them,<br>
 * and so is every such member of a party that attacks one; everyone else is fought as usual.
 * @author Mobius
 */
public class GatekeeperZombie extends Script
{
	// NPC
	private static final int GATEKEEPER_ZOMBIE = 22136;
	
	// Item
	private static final int PAGAN_MARK = 8067;
	
	// Misc
	private static final int MAX_LEVEL = 73;
	private static final int PARTY_RANGE = 1500;
	private static final Location RUNE_TOWNSHIP = new Location(43797, -48141, -792);
	
	private GatekeeperZombie()
	{
		addCreatureSeeId(GATEKEEPER_ZOMBIE);
		addAttackId(GATEKEEPER_ZOMBIE);
	}
	
	/**
	 * Sends an intruder back to Rune Township; a summon counts as its owner.
	 * @param npc The gatekeeper.
	 * @param creature The creature it saw.
	 */
	@Override
	public void onCreatureSee(Npc npc, Creature creature)
	{
		final Player player = creature.isSummon() ? creature.asSummon().getOwner() : creature.asPlayer();
		if ((player != null) && isIntruder(player))
		{
			player.teleToLocation(RUNE_TOWNSHIP);
		}
	}
	
	/**
	 * Sends the intruders of the attacking party within 1500 back to Rune Township.
	 * @param npc The gatekeeper.
	 * @param attacker The attacking player.
	 * @param damage The damage dealt.
	 * @param isSummon Whether a summon dealt it.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		final Party party = attacker.getParty();
		if (party == null)
		{
			return;
		}
		
		for (Player member : party.getMembers())
		{
			if ((npc.calculateDistance3D(member) <= PARTY_RANGE) && isIntruder(member))
			{
				member.teleToLocation(RUNE_TOWNSHIP);
			}
		}
	}
	
	/**
	 * Tells whether a player may not enter: below level 73 and without a Pagan's Mark.
	 * @param player The player to check.
	 * @return {@code true} when the player has to leave.
	 */
	private static boolean isIntruder(Player player)
	{
		return (player.getLevel() < MAX_LEVEL) && (player.getInventory().getItemByItemId(PAGAN_MARK) == null);
	}
	
	public static void main(String[] args)
	{
		new GatekeeperZombie();
	}
}
