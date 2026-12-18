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
package custom.ShadowWeapons;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;

/**
 * This class handles the artificial intelligence for {@code ShadowWeapons}.<br>
 * It defines the behaviors and actions performed by these entities.
 * @author Nyaran, jurchiks, Mobius
 */
public class ShadowWeapons extends Script
{
	// @formatter:off
	private static final int[] NPCS =
	{
		30037, 30066, 30070, 30109, 30115, 30120, 30174, 30175, 30176, 30187,
		30191, 30195, 30288, 30289, 30290, 30297, 30373, 30462, 30474, 30498,
		30499, 30500, 30503, 30504, 30505, 30508, 30511, 30512, 30513, 30594,
		30595, 30676, 30677, 30681, 30685, 30687, 30689, 30694, 30699, 30704,
		30845, 30847, 30849, 30854, 30857, 30862, 30865, 30894, 30897, 30900,
		30905, 30910, 30913, 31269, 31272, 31276, 31279, 31285, 31288, 31314,
		31317, 31321, 31324, 31326, 31328, 31331, 31334, 31336, 31755, 31958,
		31961, 31965, 31968, 31974, 31977, 31996, 32092, 32093, 32094, 32095,
		32096, 32097, 32098
	};
	// @formatter:on
	/**
	 * Private constructor for the {@code ShadowWeapons} class.<br>
	 * This constructor initializes the script by registering NPCs and talk IDs.
	 */
	private ShadowWeapons()
	{
		addStartNpc(NPCS);
		addTalkId(NPCS);
	}
	
	/**
	 * Handles the interaction when a player talks to an {@code Npc}.<br>
	 * It checks for specific quest items and determines which HTML file to display.
	 * @param npc The {@code Npc} that was interacted with.
	 * @param player The {@code Player} who initiated the talk.
	 * @return The name of the HTML file to be displayed to the player.
	 */
	@Override
	public String onTalk(Npc npc, Player player)
	{
		String htmltext;
		final boolean hasD = hasQuestItems(player, 8869); // Shadow Item Exchange Coupon (D-Grade)
		final boolean hasC = hasQuestItems(player, 8870); // Shadow Item Exchange Coupon (C-Grade)
		if (hasD || hasC)
		{
			if (!hasD)
			{
				htmltext = "exchange_c.html";
			}
			else if (!hasC)
			{
				htmltext = "exchange_d.html";
			}
			else
			{
				htmltext = "exchange_both.html";
			}
		}
		else
		{
			htmltext = "exchange_no.html";
		}
		
		return htmltext;
	}
	
	/**
	 * This is the entry point for the {@code ShadowWeapons} class.<br>
	 * It initializes a new instance of the script.
	 * @param args The command line arguments.
	 */
	public static void main(String[] args)
	{
		new ShadowWeapons();
	}
}
