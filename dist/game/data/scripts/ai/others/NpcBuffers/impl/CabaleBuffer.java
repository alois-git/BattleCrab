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
package ai.others.NpcBuffers.impl;

import org.l2jmobius.gameserver.data.xml.SkillData;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.sevensigns.SevenSigns;
import org.l2jmobius.gameserver.mechanics.skill.BuffInfo;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.network.enums.ChatType;

/**
 * This class handles the artificial intelligence for the {@code Preacher of Doom} and {@code Orator of Revelations} NPCs.<br>
 * It manages their specific behaviors and actions as a {@code Script}.
 * @author UnAfraid, malyelfik
 */
public class CabaleBuffer extends Script
{
	private static final int DISTANCE_TO_WATCH_OBJECT = 900;
	
	// Messages
	protected static final String[] ORATOR_MSG =
	{
		"The day of judgment is near!",
		"The prophecy of darkness has been fulfilled!",
		"As foretold in the prophecy of darkness, the era of chaos has begun!",
		"The prophecy of darkness has come to pass!"
	};
	protected static final String[] PREACHER_MSG =
	{
		"This world will soon be annihilated!",
		"All is lost! Prepare to meet the goddess of death!",
		"All is lost! The prophecy of destruction has been fulfilled!",
		"The end of time has come! The prophecy of destruction has been fulfilled!"
	};
	
	// Skills
	private static final int ORATOR_FIGTER = 4364;
	private static final int ORATOR_MAGE = 4365;
	private static final int PREACHER_FIGTER = 4361;
	private static final int PREACHER_MAGE = 4362;
	
	/**
	 * Private constructor for the {@code CabaleBuffer} class.<br>
	 * This constructor initializes the required NPC IDs for first talk and spawning.<br>
	 * It registers both the Orator and Preacher NPCs.
	 */
	private CabaleBuffer()
	{
		addFirstTalkId(SevenSigns.ORATOR_NPC_ID, SevenSigns.PREACHER_NPC_ID);
		addSpawnId(SevenSigns.ORATOR_NPC_ID, SevenSigns.PREACHER_NPC_ID);
	}
	
	/**
	 * Handles the timer events of the {@code CabaleBuffer} NPCs.<br>
	 * It runs the buff casting and the periodic shouts of the spawned NPC.
	 * @param event The name of the timer event.
	 * @param npc The {@code Npc} bound to the timer.
	 * @param player The {@code Player} bound to the timer, or {@code null}.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case "CABAL_AI":
			{
				if ((npc == null) || !npc.isSpawned())
				{
					return;
				}
				
				boolean isBuffAWinner = false;
				boolean isBuffALoser = false;
				
				final int winningCabal = SevenSigns.getInstance().getCabalHighestScore();
				int losingCabal = SevenSigns.CABAL_NULL;
				if (winningCabal == SevenSigns.CABAL_DAWN)
				{
					losingCabal = SevenSigns.CABAL_DUSK;
				}
				else if (winningCabal == SevenSigns.CABAL_DUSK)
				{
					losingCabal = SevenSigns.CABAL_DAWN;
				}
				
				for (Player nearbyPlayer : World.getVisibleObjects(npc, Player.class))
				{
					if ((nearbyPlayer == null) || nearbyPlayer.isInvul())
					{
						continue;
					}
					
					final int playerCabal = SevenSigns.getInstance().getPlayerCabal(nearbyPlayer.getObjectId());
					if ((playerCabal == winningCabal) && (playerCabal != SevenSigns.CABAL_NULL) && (npc.getId() == SevenSigns.ORATOR_NPC_ID))
					{
						if (!nearbyPlayer.isMageClass())
						{
							if (handleCast(npc, nearbyPlayer, ORATOR_FIGTER))
							{
								if (getAbnormalLevel(nearbyPlayer, ORATOR_FIGTER) == 2)
								{
									broadcastSay(npc, nearbyPlayer.getName() + "! I give you the blessing of prophecy!", 500);
								}
								else
								{
									broadcastSay(npc, "I bestow upon you a blessing!", 1);
								}
								
								isBuffAWinner = true;
								continue;
							}
						}
						else
						{
							if (handleCast(npc, nearbyPlayer, ORATOR_MAGE))
							{
								if (getAbnormalLevel(nearbyPlayer, ORATOR_MAGE) == 2)
								{
									broadcastSay(npc, nearbyPlayer.getName() + "! I bestow upon you the authority of the abyss!", 500);
								}
								else
								{
									broadcastSay(npc, "Herald of the new era, open your eyes!", 1);
								}
								
								isBuffAWinner = true;
								continue;
							}
						}
					}
					else if ((playerCabal == losingCabal) && (playerCabal != SevenSigns.CABAL_NULL) && (npc.getId() == SevenSigns.PREACHER_NPC_ID))
					{
						if (!nearbyPlayer.isMageClass())
						{
							if (handleCast(npc, nearbyPlayer, PREACHER_FIGTER))
							{
								if (getAbnormalLevel(nearbyPlayer, PREACHER_FIGTER) == 2)
								{
									broadcastSay(npc, "A curse upon you!", 500);
								}
								else
								{
									broadcastSay(npc, "You don't have any hope! Your end has come!", 1);
								}
								
								isBuffALoser = true;
								continue;
							}
						}
						else
						{
							if (handleCast(npc, nearbyPlayer, PREACHER_MAGE))
							{
								if (getAbnormalLevel(nearbyPlayer, PREACHER_MAGE) == 2)
								{
									broadcastSay(npc, nearbyPlayer.getName() + "! You might as well give up!", 500);
								}
								else
								{
									broadcastSay(npc, nearbyPlayer.getName() + "! You bring an ill wind!", 1);
								}
								
								isBuffALoser = true;
								continue;
							}
						}
					}
					
					if (isBuffAWinner && isBuffALoser)
					{
						break;
					}
				}
				break;
			}
			case "TALK":
			{
				if ((npc != null) && !npc.isDecayed())
				{
					String[] messages = ORATOR_MSG;
					if (npc.getId() == SevenSigns.PREACHER_NPC_ID)
					{
						messages = PREACHER_MSG;
					}
					
					broadcastSay(npc, getRandomEntry(messages), -1);
				}
				break;
			}
		}
	}
	
	/**
	 * Handles the initial interaction between a {@code Player} and an {@code Npc}.<br>
	 * This method is triggered when a player speaks to the NPC for the first time.
	 * @param npc The {@code Npc} entity that is being interacted with.
	 * @param player The {@code Player} entity who initiated the conversation.
	 * @return A {@code String} containing the dialogue response, or {@code null}.
	 */
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		return null;
	}
	
	/**
	 * This method is called when an {@code Npc} spawns.<br>
	 * It initializes the AI and talk tasks for the NPC.<br>
	 * The tasks are scheduled to start after a delay.
	 * @param npc The {@code Npc} instance that was spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		startScriptTimer("CABAL_AI", 3000, 3000, npc);
		startScriptTimer("TALK", 60000, 60000, npc);
	}
	
	/**
	 * For each known player in range, cast either the positive or negative buff.<br>
	 * The stats affected depend on the player type, either a fighter or a mystic.<br>
	 * <br>
	 * Curse of Destruction (Loser)<br>
	 * - Fighters: -25% Accuracy, -25% Effect Resistance<br>
	 * - Mystics: -25% Casting Speed, -25% Effect Resistance<br>
	 * <br>
	 * <br>
	 * Blessing of Prophecy (Winner)<br>
	 * - Fighters: +25% Max Load, +25% Effect Resistance<br>
	 * - Mystics: +25% Magic Cancel Resist, +25% Effect Resistance<br>
	 * @param npc
	 * @param player
	 * @param skillId
	 * @return
	 */
	private boolean handleCast(Npc npc, Player player, int skillId)
	{
		if (player.isDead() || !player.isSpawned() || !npc.isInsideRadius3D(player, DISTANCE_TO_WATCH_OBJECT))
		{
			return false;
		}
		
		boolean doCast = false;
		int skillLevel = 1;
		
		final int level = getAbnormalLevel(player, skillId);
		if (level == 0)
		{
			doCast = true;
		}
		else if ((level == 1) && (getRandom(100) < 5))
		{
			doCast = true;
			skillLevel = 2;
		}
		
		if (doCast)
		{
			final Skill skill = SkillData.getInstance().getSkill(skillId, skillLevel);
			npc.setTarget(player);
			npc.doCast(skill);
			return true;
		}
		
		return false;
	}
	
	/**
	 * Sends a broadcast message from an {@code Npc}.<br>
	 * The message is sent based on a random chance.<br>
	 * If the {@code chance} is -1, the message is always sent.
	 * @param npc The {@code Npc} that will send the message.
	 * @param message The text content to broadcast.
	 * @param chance A value between 0 and 10000 representing the success probability.
	 */
	public void broadcastSay(Npc npc, String message, int chance)
	{
		if (chance == -1)
		{
			npc.broadcastSay(ChatType.NPC_GENERAL, message);
		}
		else if (getRandom(10000) < chance)
		{
			npc.broadcastSay(ChatType.NPC_GENERAL, message);
		}
	}
	
	/**
	 * Retrieves the abnormal level of a specific skill for a player.<br>
	 * It checks if the player has the buff associated with {@code skillId}.<br>
	 * If the buff exists, it returns the level from the {@code Skill} object.<br>
	 * If no buff is found, it returns {@code 0}.
	 * @param player The {@code Player} whose skills are being checked.
	 * @param skillId The unique identifier for the skill.
	 * @return The abnormal level of the skill or {@code 0} if not active.
	 */
	public int getAbnormalLevel(Player player, int skillId)
	{
		final BuffInfo info = player.getEffectList().getBuffInfoBySkillId(skillId);
		return (info != null) ? info.getSkill().getAbnormalLevel() : 0;
	}
	
	/**
	 * This is the entry point for the {@code CabaleBuffer} class.<br>
	 * It initializes a new instance of the script to start the program.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new CabaleBuffer();
	}
}
