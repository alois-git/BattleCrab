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
package ai.others.Servitors;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.Summon;
import org.l2jmobius.gameserver.mechanics.events.EventType;
import org.l2jmobius.gameserver.mechanics.events.ListenerRegisterType;
import org.l2jmobius.gameserver.mechanics.events.annotations.Id;
import org.l2jmobius.gameserver.mechanics.events.annotations.RegisterEvent;
import org.l2jmobius.gameserver.mechanics.events.annotations.RegisterType;
import org.l2jmobius.gameserver.mechanics.events.holders.actor.creature.OnCreatureAttacked;
import org.l2jmobius.gameserver.mechanics.events.holders.actor.creature.OnCreatureDeath;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.network.serverpackets.NpcSay;

/**
 * Handles the artificial intelligence for the {@code SinEater} NPC.<br>
 * This script defines the behaviors and reactions of this specific creature.
 * @author St3eT
 */
public class SinEater extends Script
{
	// NPCs
	private static final int SIN_EATER = 12564;
	
	/**
	 * Private constructor for the {@code SinEater} class.<br>
	 * This prevents other classes from creating new instances of this script.
	 */
	private SinEater()
	{
		addSummonSpawnId(SIN_EATER);
		addSummonTalkId(SIN_EATER);
	}
	
	/**
	 * Handles specific events for the {@code SinEater} script.<br>
	 * This method processes logic based on the provided event type.<br>
	 * It handles special dialogue and timers when a player talks to an NPC.
	 * @param event The name of the event being triggered.
	 * @param npc The {@code Npc} instance involved in the event.
	 * @param player The {@code Player} instance involved in the event.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if (event.equals("TALK") && (player != null) && (player.getSummon() != null))
		{
			if (getRandom(100) < 30)
			{
				final int random = getRandom(100);
				final Summon summon = player.getSummon();
				if (random < 20)
				{
					broadcastSummonSay(summon, "Yawwwwn! It's so boring here. We should go and find some action!");
				}
				else if (random < 40)
				{
					broadcastSummonSay(summon, "Hey, if you continue to waste time you will never finish your penance!");
				}
				else if (random < 60)
				{
					broadcastSummonSay(summon, "I know you don't like me. The feeling is mutual!");
				}
				else if (random < 80)
				{
					broadcastSummonSay(summon, "I need a drink.");
				}
				else
				{
					broadcastSummonSay(summon, "Oh, this is dragging on too long... At this rate I won't make it home before the seven seals are broken.");
				}
			}
			
			startScriptTimer("TALK", 60000, player);
		}
	}
	
	/**
	 * Handles the logic when a creature dies.<br>
	 * This method triggers random dialogue for the {@code Summon}.<br>
	 * It selects one of three possible messages based on a random chance.
	 * @param event The {@code OnCreatureDeath} event containing the target data.
	 */
	@RegisterEvent(EventType.ON_CREATURE_DEATH)
	@RegisterType(ListenerRegisterType.NPC)
	@Id(SIN_EATER)
	public void onCreatureKill(OnCreatureDeath event)
	{
		final int random = getRandom(100);
		final Summon summon = event.getTarget().asSummon();
		if (random < 30)
		{
			broadcastSummonSay(summon, "Oh, this is just great! What are you going to do now?");
		}
		else if (random < 70)
		{
			broadcastSummonSay(summon, "You inconsiderate moron! Can't you even take care of little old me?!");
		}
		else
		{
			broadcastSummonSay(summon, "Oh no! The man who eats one's sins has died! Penitence is further away~!");
		}
	}
	
	/**
	 * Handles the logic when a creature is attacked.<br>
	 * This method triggers random dialogue for summons based on an attack event.
	 * @param event The {@code OnCreatureAttacked} event containing target information.
	 */
	@RegisterEvent(EventType.ON_CREATURE_ATTACKED)
	@RegisterType(ListenerRegisterType.NPC)
	@Id(SIN_EATER)
	public void onCreatureAttacked(OnCreatureAttacked event)
	{
		if (getRandom(100) < 30)
		{
			final int random = getRandom(100);
			final Summon summon = event.getTarget().asSummon();
			if (random < 35)
			{
				broadcastSummonSay(summon, "Oh, that smarts!");
			}
			else if (random < 70)
			{
				broadcastSummonSay(summon, "Hey, master! Pay attention! I'm dying over here!");
			}
			else
			{
				broadcastSummonSay(summon, "What have I done to deserve this?");
			}
		}
	}
	
	/**
	 * This method is called when a new {@code Summon} is spawned.<br>
	 * It triggers a random dialogue for the summon.<br>
	 * It also starts a quest timer for the owner of the summon.
	 * @param summon The {@code Summon} instance that was just created.
	 */
	@Override
	public void onSummonSpawn(Summon summon)
	{
		broadcastSummonSay(summon, getRandomBoolean() ? "Hey, it seems like you need my help, doesn't it?" : "Almost got it... Ouch! Stop! Damn these bloody manacles!");
		startScriptTimer("TALK", 60000, summon.getOwner());
	}
	
	/**
	 * Handles the logic for when a player talks to a {@code Summon}.<br>
	 * This method triggers random dialogue lines based on a small chance.
	 * @param summon The {@code Summon} entity that is being interacted with.
	 */
	@Override
	public void onSummonTalk(Summon summon)
	{
		if (getRandom(100) < 10)
		{
			final int random = getRandom(100);
			if (random < 25)
			{
				broadcastSummonSay(summon, "Using a special skill here could trigger a bloodbath!");
			}
			else if (random < 50)
			{
				broadcastSummonSay(summon, "Hey, what do you expect of me?");
			}
			else if (random < 75)
			{
				broadcastSummonSay(summon, "Ugggggh! Push! It's not coming out!");
			}
			else
			{
				broadcastSummonSay(summon, "Ah, I missed the mark!");
			}
		}
	}
	
	/**
	 * Sends a general chat message from a specific summon to all players.<br>
	 * This method creates an {@code NpcSay} packet with the provided text.
	 * @param summon The {@code Summon} entity that will speak.
	 * @param string The message content to be broadcasted.
	 */
	private void broadcastSummonSay(Summon summon, String string)
	{
		summon.broadcastPacket(new NpcSay(summon.getObjectId(), ChatType.NPC_GENERAL, summon.getId(), string));
	}
	
	/**
	 * This is the main entry point for the {@code SinEater} class.<br>
	 * It initializes a new instance of the {@code SinEater} script.
	 * @param args Command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new SinEater();
	}
}
