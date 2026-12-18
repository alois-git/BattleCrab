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
package ai.others.ArenaManager;

import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.itemcontainer.Inventory;
import org.l2jmobius.gameserver.entity.zone.ZoneId;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;
import org.l2jmobius.gameserver.network.SystemMessageId;

/**
 * This class handles the artificial intelligence for the {@code ArenaManager}.<br>
 * It manages the logic and behaviors required to run arena-based activities.
 * @author St3eT
 */
public class ArenaManager extends Script
{
	// NPCs
	private static final int[] ARENA_MANAGER =
	{
		31225, // Arena Manager (MRT)
		31226, // Arena Director (Coliseum)
	};
	private static final SkillHolder CP_RECOVERY = new SkillHolder(4380, 1); // Arena: CP Recovery
	// Misc
	private static final int CP_COST = 100;
	
	/**
	 * Private constructor for the {@code ArenaManager} class.<br>
	 * This constructor initializes the required NPCs and talk IDs.<br>
	 * It prevents other classes from creating new instances of this manager.
	 */
	private ArenaManager()
	{
		addStartNpc(ARENA_MANAGER);
		addTalkId(ARENA_MANAGER);
		addFirstTalkId(ARENA_MANAGER);
	}
	
	/**
	 * Handles specific events for the arena manager.<br>
	 * It processes requests for recovery and buffs based on the {@code event} string.<br>
	 * The method checks if the {@code Player} has enough adena to perform the action.
	 * @param event The name of the event to trigger.
	 * @param npc The {@code Npc} performing the action.
	 * @param player The {@code Player} receiving the action.
	 * @return The result of the super class method call.
	 */
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		if (event.equals("CPrecovery"))
		{
			if (player.getAdena() >= CP_COST)
			{
				takeItems(player, Inventory.ADENA_ID, CP_COST);
				startScriptTimer("CPrecovery_delay", 2000, npc, player);
			}
			else
			{
				player.sendPacket(SystemMessageId.YOU_DO_NOT_HAVE_ENOUGH_ADENA);
			}
		}
		
		return null;
	}
	
	/**
	 * Handles the timers of the arena manager.<br>
	 * It casts the recovery skill on the player once the recovery delay has passed.
	 * @param event The name of the timer.
	 * @param npc The {@code Npc} performing the action.
	 * @param player The {@code Player} receiving the action.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		if (event.equals("CPrecovery_delay"))
		{
			if ((player != null) && !player.isInsideZone(ZoneId.PVP))
			{
				npc.setTarget(player);
				npc.doCast(CP_RECOVERY.getSkill());
			}
		}
	}
	
	/**
	 * This method handles the first interaction between a {@code Player} and an {@code Npc}.<br>
	 * It determines which dialogue file to display based on the NPC's unique ID.
	 * @param npc The {@code Npc} entity that is being spoken to.
	 * @param player The {@code Player} entity who initiated the conversation.
	 * @return A {@code String} representing the path to the HTML dialogue file.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		return npc.getId() + ".html";
	}
	
	/**
	 * This is the entry point for the {@code ArenaManager} application.<br>
	 * It initializes a new instance of the {@code ArenaManager} class.
	 * @param args Command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new ArenaManager();
	}
}
