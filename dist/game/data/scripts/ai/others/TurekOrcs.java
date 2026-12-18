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

import org.l2jmobius.gameserver.ai.Intention;
import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * This class defines the artificial intelligence for {@code TurekOrcs}.<br>
 * It handles behaviors where the mobs flee from combat and return with assistance.
 * @author GKR, Mobius
 */

public class TurekOrcs extends Script
{
	// NPCs
	private static final int[] MOBS =
	{
		20494, // Turek War Hound
		20495, // Turek Orc Warlord
		20497, // Turek Orc Skirmisher
		20498, // Turek Orc Supplier
		20499, // Turek Orc Footman
		20500, // Turek Orc Sentinel
	};
	// Misc
	
	private static final String[] MESSAGES =
	{
		"We shall see about that!",
		"I will definitely repay this humiliation!",
		"Retreat!",
		"Tactical retreat!",
		"Mass fleeing!",
		"It's stronger than expected!",
		"I'll kill you next time!",
		"I'll definitely kill you next time!",
		"Oh! How strong!",
		"Invader!",
		"There is no reason for you to kill me! I have nothing you need!",
		"Someday you will pay!",
		"I won't just stand still while you hit me.",
		"Stop hitting!",
		"It hurts to the bone!",
		"Am I the neighborhood drum for beating!",
		"Follow me if you want!",
		"Surrender!",
		"Oh, I'm dead!",
		"I'll be back!",
		"I'll give you ten million arena if you let me live!"
	};
	
	/**
	 * Initializes the {@code TurekOrcs} script.<br>
	 * Registers the required attack, event, and move IDs for all mobs in the {@code MOBS} array.
	 */
	private TurekOrcs()
	{
		addAttackId(MOBS);
		addEventReceivedId(MOBS);
		addMoveFinishedId(MOBS);
	}
	
	/**
	 * Handles specific events for the {@code TurekOrcs} AI.<br>
	 * This method checks if an NPC should return home based on its health and state.<br>
	 * It updates the internal state variables of the {@code Npc}.
	 * @param event The name of the event to process.
	 * @param npc The {@code Npc} instance involved in the event.
	 * @param player The {@code Player} instance involved in the event.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if (event.equalsIgnoreCase("checkState") && !npc.isDead() && (npc.getAI().getIntention() != Intention.ATTACK))
		{
			if ((npc.getCurrentHp() > (npc.getMaxHp() * 0.7)) && (npc.getVariables().getInt("state") == 2))
			{
				npc.getVariables().set("state", 3);
				npc.asAttackable().returnHome();
			}
			else
			{
				npc.getVariables().remove("state");
			}
		}
	}
	
	/**
	 * Handles the logic when an {@code Npc} is attacked by a {@code Player}.<br>
	 * It checks if the {@code Npc} should flee based on its health and AI values.<br>
	 * If conditions are met, it broadcasts a message and moves to a retreat location.
	 * @param npc The {@code Npc} being attacked.
	 * @param attacker The {@code Player} performing the attack.
	 * @param damage The amount of damage dealt.
	 * @param isSummon Whether the attack comes from a summon.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		if (!npc.getVariables().hasVariable("isHit"))
		{
			npc.getVariables().set("isHit", 1);
		}
		else if ((npc.getCurrentHp() < (npc.getMaxHp() * 0.5)) && (npc.getCurrentHp() > (npc.getMaxHp() * 0.3)) && (attacker.getCurrentHp() > (attacker.getMaxHp() * 0.25)) && npc.getParameters().contains("fleeX") && npc.getParameters().contains("fleeY") && npc.getParameters().contains("fleeZ") && (npc.getVariables().getInt("state") == 0) && (getRandom(100) < 10))
		{
			// Say and flee
			npc.broadcastSay(ChatType.GENERAL, getRandomEntry(MESSAGES));
			npc.disableCoreAI(true); // to avoid attacking behaviour, while flee
			npc.setRunning();
			final StatSet parameters = npc.getParameters();
			final int fleeX = parameters.getInt("fleeX");
			final int fleeY = parameters.getInt("fleeY");
			final int fleeZ = parameters.getInt("fleeZ");
			npc.getAI().setIntentionMoveTo(new Location(fleeX, fleeY, fleeZ));
			npc.getVariables().set("state", 1);
			npc.getVariables().set("attacker", attacker.getObjectId());
		}
	}
	
	/**
	 * Handles events received by an {@code Npc}.<br>
	 * This method checks for specific event names and updates the behavior of the receiving NPC.<br>
	 * It can trigger state changes or set new intentions based on the provided references.
	 * @param eventName The name of the event being triggered.
	 * @param sender The {@code Npc} that sent the event.
	 * @param receiver The {@code Npc} that is receiving the event.
	 * @param reference A {@code WorldObject} associated with the event, which may be {@code null}.
	 * @return The result of the superclass method call.
	 */
	@Override
	public String onEventReceived(String eventName, Npc sender, Npc receiver, WorldObject reference)
	{
		if (eventName.equals("WARNING") && !receiver.isDead() && (receiver.getAI().getIntention() != Intention.ATTACK) && (reference != null))
		{
			final Player player = reference.asPlayer();
			if ((player != null) && !player.isDead())
			{
				receiver.getVariables().set("state", 3);
				receiver.setRunning();
				receiver.asAttackable().addDamageHate(player, 0, 99999);
				receiver.getAI().setIntentionAttack(player);
			}
		}
		
		return super.onEventReceived(eventName, sender, receiver, reference);
	}
	
	/**
	 * Handles the logic when an {@code Npc} finishes its movement.<br>
	 * This method checks if the {@code Npc} has reached its designated flee point.<br>
	 * It updates the NPC state and triggers specific behaviors based on current variables.
	 * @param npc The {@code Npc} instance that finished moving.
	 */
	@Override
	public void onMoveFinished(Npc npc)
	{
		// NPC reaches flee point
		if (npc.getVariables().getInt("state") == 1)
		{
			final StatSet parameters = npc.getParameters();
			final int fleeX = parameters.getInt("fleeX");
			final int fleeY = parameters.getInt("fleeY");
			final int fleeZ = parameters.getInt("fleeZ");
			if ((npc.getX() == fleeX) && (npc.getY() == fleeY))
			{
				npc.disableCoreAI(false);
				startScriptTimer("checkState", 15000, npc);
				npc.getVariables().set("state", 2);
				npc.broadcastEvent("WARNING", 400, World.getPlayer(npc.getVariables().getInt("attacker")));
			}
			else
			{
				npc.getAI().setIntentionMoveTo(new Location(fleeX, fleeY, fleeZ));
			}
		}
		else if ((npc.getVariables().getInt("state") == 3) && npc.staysInSpawnLoc())
		{
			npc.disableCoreAI(false);
			npc.getVariables().remove("state");
		}
	}
	
	/**
	 * This is the entry point for the {@code TurekOrcs} class.<br>
	 * It initializes a new instance of the script.
	 * @param args The command line arguments.
	 */
	public static void main(String[] args)
	{
		new TurekOrcs();
	}
}
