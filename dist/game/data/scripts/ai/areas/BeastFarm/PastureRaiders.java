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
package ai.areas.BeastFarm;

import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.geoengine.GeoEngine;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.util.ArrayUtil;
import org.l2jmobius.gameserver.util.LocationUtil;

/**
 * Raiders of Pastureland run away from the spot where a monster of their clan fell.
 * @author Mobius
 */
public class PastureRaiders extends Script
{
	// Monsters of the NONPET clan whose death scares the raiders.
	private static final int[] CLAN_MEMBERS =
	{
		21443, // Raider of Pastureland
		21444, // Raider of Pastureland
		21445, // Alpen Bandersnatch
		21446, // Raider of Pastureland
		21447, // Raider of Pastureland
		21448, // Raider of Pastureland
		21449, // Raider of Pastureland
		21450, // Alpen Grendel
	};
	// Raiders with the retail warrior_flee_form_clan AI.
	private static final int[] RAIDERS =
	{
		21443,
		21446,
		21447,
		21449,
	};
	private static final int CLAN_HELP_RANGE = 300;
	private static final int FLEE_DISTANCE = 800;
	
	private PastureRaiders()
	{
		addKillId(CLAN_MEMBERS);
	}
	
	@Override
	public void onKill(Npc npc, Player killer, boolean isSummon)
	{
		World.forEachVisibleObjectInRange(npc, Npc.class, CLAN_HELP_RANGE, raider ->
		{
			if (!ArrayUtil.contains(RAIDERS, raider.getId()) || raider.isDead())
			{
				return;
			}
			
			raider.setRunning();
			final double radians = Math.toRadians(LocationUtil.calculateAngleFrom(npc, raider));
			final int raiderX = raider.getX();
			final int raiderY = raider.getY();
			final int raiderZ = raider.getZ();
			final int posX = (int) (raiderX + (FLEE_DISTANCE * Math.cos(radians)));
			final int posY = (int) (raiderY + (FLEE_DISTANCE * Math.sin(radians)));
			final Location destination = GeoEngine.getInstance().getValidLocation(raiderX, raiderY, raiderZ, posX, posY, raiderZ, raider.getInstanceWorld());
			raider.getAI().setIntentionMoveTo(destination);
		});
	}
	
	public static void main(String[] args)
	{
		new PastureRaiders();
	}
}
