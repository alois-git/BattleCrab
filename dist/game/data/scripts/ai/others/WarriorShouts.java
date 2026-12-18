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

import java.util.HashMap;
import java.util.Map;

import org.l2jmobius.commons.util.Rnd;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.network.serverpackets.NpcSay;
import org.l2jmobius.gameserver.util.StatSet;

/**
 * Monsters with ShoutMsg parameters shout like the retail warrior AI: on spawn, now and then while idle or fighting, and when they die.
 * @author Mobius
 */
public class WarriorShouts extends Script
{
	private static final int[] NPCS =
	{
		20376, // Varikan Brigand Leader
		20398, // Vrykolakas
		20520, // Pirate Captain Uthanka
		20522, // White Fang
		20738, // Kobold Looter Bepook
	};
	private static final String TIMER = "SHOUT";
	private static final Map<Integer, String> TEXTS = new HashMap<>();
	static
	{
		TEXTS.put(1000092, "The sparkling mithril of the midget Dwarfs and their pretty treasures! I'll get them all!");
		TEXTS.put(1000093, "Where are all the fearful midgets and sparkling things?");
		TEXTS.put(1000094, "Hand over your pretty treasures!");
		TEXTS.put(1000095, "Hey! You should have run away!");
		TEXTS.put(1000099, "Ta-da! Utanka has returned!");
		TEXTS.put(1000100, "Wah, ha, ha, ha! Utanka has taken over this island today!");
		TEXTS.put(1000101, "Whew! He's quite a guy!");
		TEXTS.put(1000102, "How exasperating and unfair to have things happen in such a meaningless way like this...");
		TEXTS.put(1000103, "This world should be filled with fear and sadness...");
		TEXTS.put(1000104, "I won't forgive the world that cursed me!");
		TEXTS.put(1000105, "I'll make everyone feel the same suffering as me!");
		TEXTS.put(1000106, "I'll give you a curse that you'll never be able to remove forever!");
		TEXTS.put(1000142, "I will never forgive the Pixy Murika... that is trying to... kill us!");
		TEXTS.put(1000143, "Attack all the dull and stupid followers of Murika!");
		TEXTS.put(1000144, "I didn't have any idea about such ambitions!");
		TEXTS.put(1000145, "This is not the end... It's just the beginning.");
		TEXTS.put(1000154, "Hail Varika!!");
		TEXTS.put(1000155, "Nobody can stop us!");
		TEXTS.put(1000156, "You move slowly!");
		TEXTS.put(1000157, "Varika! Go first!");
	}
	
	private WarriorShouts()
	{
		addSpawnId(NPCS);
		addKillId(NPCS);
	}
	
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if (!event.equals(TIMER) || (npc == null))
		{
			return;
		}
		
		if (npc.isDead() || !npc.isSpawned())
		{
			cancelScriptTimer(TIMER, npc);
			return;
		}
		
		if (npc.isInCombat())
		{
			if (Rnd.get(100) < 10)
			{
				shout(npc, "ShoutMsg3");
			}
		}
		else if (Rnd.get(1000) < 17)
		{
			shout(npc, "ShoutMsg2");
		}
	}
	
	@Override
	public void onSpawn(Npc npc)
	{
		shout(npc, "ShoutMsg1");
		final StatSet parameters = npc.getParameters();
		if ((parameters.getInt("ShoutMsg2", 0) > 0) || (parameters.getInt("ShoutMsg3", 0) > 0))
		{
			startScriptTimer(TIMER, 10000, npc, true);
		}
	}
	
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		cancelScriptTimer(TIMER, npc);
		if (Rnd.get(100) < 30)
		{
			shout(npc, "ShoutMsg4");
		}
	}
	
	/**
	 * Shouts the text of a ShoutMsg parameter to the players who see the {@code Npc}.
	 * @param npc The shouting {@code Npc}.
	 * @param parameter The ShoutMsg parameter name.
	 */
	private void shout(Npc npc, String parameter)
	{
		final String text = TEXTS.get(npc.getParameters().getInt(parameter, 0));
		if (text == null)
		{
			return;
		}
		
		World.broadcastToVisiblePlayers(npc, new NpcSay(npc, ChatType.NPC_SHOUT, text));
	}
	
	public static void main(String[] args)
	{
		new WarriorShouts();
	}
}
