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
package ai.others.VillageMaster.GuildMaster;

import java.util.EnumMap;
import java.util.EnumSet;
import java.util.HashSet;
import java.util.Iterator;
import java.util.Set;
import java.util.logging.Logger;

import org.l2jmobius.gameserver.config.PlayerConfig;
import org.l2jmobius.gameserver.data.enums.CategoryType;
import org.l2jmobius.gameserver.data.xml.CategoryData;
import org.l2jmobius.gameserver.data.xml.ClassListData;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.enums.creature.Race;
import org.l2jmobius.gameserver.entity.actor.enums.player.PlayerClass;
import org.l2jmobius.gameserver.entity.actor.holders.player.ClassType;
import org.l2jmobius.gameserver.entity.actor.holders.player.SubClassHolder;
import org.l2jmobius.gameserver.mechanics.olympiad.Olympiad;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.network.SystemMessageId;
import org.l2jmobius.gameserver.network.serverpackets.MagicSkillUse;
import org.l2jmobius.gameserver.network.serverpackets.NpcHtmlMessage;

/**
 * Guild masters greet players and handle sub-class creation, change and replacement.<br>
 * Each master only offers the sub-classes of its own race and occupation group.
 * @author Mobius
 */
public class GuildMaster extends Script
{
	private static final Logger LOGGER = Logger.getLogger(GuildMaster.class.getName());
	
	// NPCs
	private static final Set<Integer> DARK_ELF_MASTERS = Set.of(30195, 30290, 30297, 30358, 30462, 30474, 30699, 30862, 30910, 31285, 31324, 31334, 31974, 32096);
	private static final Set<Integer> DWARF_MASTERS = Set.of(30498, 30499, 30503, 30504, 30511, 30512, 30520, 30525, 30594, 30595, 30676, 30677, 30685, 30687, 30845, 30847, 30894, 30897, 31269, 31272, 31314, 31317, 31958, 31961, 32092, 32093);
	public static final Set<Integer> FIGHTER_MASTERS = Set.of(30026, 30066, 30109, 30187, 30288, 30373, 30689, 30849, 30900, 31276, 31321, 31965, 32094);
	private static final Set<Integer> MYSTIC_MASTERS = Set.of(30115, 30174, 30175, 30176, 30694, 30854, 31331, 31755, 31996, 32098);
	private static final Set<Integer> ORC_MASTERS = Set.of(30500, 30505, 30508, 30513, 30565, 30681, 30704, 30865, 30913, 31288, 31326, 31336, 31977, 32097);
	public static final Set<Integer> PRIEST_MASTERS = Set.of(30031, 30037, 30070, 30120, 30154, 30191, 30289, 30857, 30905, 31279, 31328, 31968, 32095);
	
	// Sub-classes
	private static final Set<PlayerClass> MAIN_SUBCLASS_SET;
	private static final Set<PlayerClass> NEVER_SUBCLASSED = EnumSet.of(PlayerClass.OVERLORD, PlayerClass.WARSMITH);
	private static final Set<PlayerClass> SUBCLASS_SET_1 = EnumSet.of(PlayerClass.DARK_AVENGER, PlayerClass.PALADIN, PlayerClass.TEMPLE_KNIGHT, PlayerClass.SHILLIEN_KNIGHT);
	private static final Set<PlayerClass> SUBCLASS_SET_2 = EnumSet.of(PlayerClass.TREASURE_HUNTER, PlayerClass.ABYSS_WALKER, PlayerClass.PLAINS_WALKER);
	private static final Set<PlayerClass> SUBCLASS_SET_3 = EnumSet.of(PlayerClass.HAWKEYE, PlayerClass.SILVER_RANGER, PlayerClass.PHANTOM_RANGER);
	private static final Set<PlayerClass> SUBCLASS_SET_4 = EnumSet.of(PlayerClass.WARLOCK, PlayerClass.ELEMENTAL_SUMMONER, PlayerClass.PHANTOM_SUMMONER);
	private static final Set<PlayerClass> SUBCLASS_SET_5 = EnumSet.of(PlayerClass.SORCERER, PlayerClass.SPELLSINGER, PlayerClass.SPELLHOWLER);
	private static final EnumMap<PlayerClass, Set<PlayerClass>> SUBCLASS_SET_MAP = new EnumMap<>(PlayerClass.class);
	static
	{
		final Set<PlayerClass> subclasses = new HashSet<>();
		for (Integer classId : CategoryData.getInstance().getCategoryByType(CategoryType.THIRD_CLASS_GROUP))
		{
			subclasses.add(PlayerClass.getPlayerClass(classId));
		}
		
		subclasses.removeAll(NEVER_SUBCLASSED);
		MAIN_SUBCLASS_SET = subclasses;
		SUBCLASS_SET_MAP.put(PlayerClass.DARK_AVENGER, SUBCLASS_SET_1);
		SUBCLASS_SET_MAP.put(PlayerClass.PALADIN, SUBCLASS_SET_1);
		SUBCLASS_SET_MAP.put(PlayerClass.TEMPLE_KNIGHT, SUBCLASS_SET_1);
		SUBCLASS_SET_MAP.put(PlayerClass.SHILLIEN_KNIGHT, SUBCLASS_SET_1);
		SUBCLASS_SET_MAP.put(PlayerClass.TREASURE_HUNTER, SUBCLASS_SET_2);
		SUBCLASS_SET_MAP.put(PlayerClass.ABYSS_WALKER, SUBCLASS_SET_2);
		SUBCLASS_SET_MAP.put(PlayerClass.PLAINS_WALKER, SUBCLASS_SET_2);
		SUBCLASS_SET_MAP.put(PlayerClass.HAWKEYE, SUBCLASS_SET_3);
		SUBCLASS_SET_MAP.put(PlayerClass.SILVER_RANGER, SUBCLASS_SET_3);
		SUBCLASS_SET_MAP.put(PlayerClass.PHANTOM_RANGER, SUBCLASS_SET_3);
		SUBCLASS_SET_MAP.put(PlayerClass.WARLOCK, SUBCLASS_SET_4);
		SUBCLASS_SET_MAP.put(PlayerClass.ELEMENTAL_SUMMONER, SUBCLASS_SET_4);
		SUBCLASS_SET_MAP.put(PlayerClass.PHANTOM_SUMMONER, SUBCLASS_SET_4);
		SUBCLASS_SET_MAP.put(PlayerClass.SORCERER, SUBCLASS_SET_5);
		SUBCLASS_SET_MAP.put(PlayerClass.SPELLSINGER, SUBCLASS_SET_5);
		SUBCLASS_SET_MAP.put(PlayerClass.SPELLHOWLER, SUBCLASS_SET_5);
	}
	
	private GuildMaster()
	{
		addFirstTalkId(DARK_ELF_MASTERS);
		addFirstTalkId(DWARF_MASTERS);
		addFirstTalkId(FIGHTER_MASTERS);
		addFirstTalkId(MYSTIC_MASTERS);
		addFirstTalkId(ORC_MASTERS);
		addFirstTalkId(PRIEST_MASTERS);
	}
	
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		if (event.startsWith("Subclass"))
		{
			subclass(npc, player, event);
			return null;
		}
		
		return event.endsWith(".htm") ? event : null;
	}
	
	@Override
	public String onFirstTalk(Npc npc, Player player)
	{
		return npc.getId() + ".htm";
	}
	
	/**
	 * Handles the sub-class menu and its add, change and replace actions.
	 * @param npc the guild master the player talks to
	 * @param player the player using the menu
	 * @param command the full {@code Subclass} command with its parameters
	 */
	private void subclass(Npc npc, Player player, String command)
	{
		// Subclasses may not be changed while a skill is in use.
		if (player.isCastingNow() || player.isAllSkillsDisabled())
		{
			player.sendPacket(SystemMessageId.SUB_CLASSES_MAY_NOT_BE_CREATED_OR_CHANGED_WHILE_A_SKILL_IS_IN_USE);
			return;
		}
		
		if (Olympiad.getInstance().isRegisteredInComp(player))
		{
			Olympiad.getInstance().unRegisterNoble(player);
		}
		
		final NpcHtmlMessage html = new NpcHtmlMessage(npc.getObjectId());
		
		// Subclasses may not be changed while a summon is active.
		if (player.hasSummon())
		{
			html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_NoSummon.htm");
			player.sendPacket(html);
			return;
		}
		
		// Subclasses may not be changed while you have exceeded your inventory limit.
		if (!player.isInventoryUnder90(true))
		{
			player.sendPacket(SystemMessageId.A_SUB_CLASS_CANNOT_BE_CREATED_OR_CHANGED_BECAUSE_YOU_HAVE_EXCEEDED_YOUR_INVENTORY_LIMIT);
			return;
		}
		
		// Subclasses may not be changed while a you are over your weight limit.
		if (player.getWeightPenalty() >= 3)
		{
			player.sendPacket(SystemMessageId.A_SUB_CLASS_CANNOT_BE_CREATED_OR_CHANGED_WHILE_YOU_ARE_OVER_YOUR_WEIGHT_LIMIT);
			return;
		}
		
		int cmdChoice = 0;
		int paramOne = 0;
		int paramTwo = 0;
		try
		{
			cmdChoice = Integer.parseInt(command.substring(9, 10).trim());
			int endIndex = command.indexOf(' ', 11);
			if (endIndex == -1)
			{
				endIndex = command.length();
			}
			
			if (command.length() > 11)
			{
				paramOne = Integer.parseInt(command.substring(11, endIndex).trim());
				if (command.length() > endIndex)
				{
					paramTwo = Integer.parseInt(command.substring(endIndex).trim());
				}
			}
		}
		catch (Exception nfe)
		{
			LOGGER.warning(GuildMaster.class.getName() + ": Wrong numeric values for command " + command);
		}
		
		Set<PlayerClass> subsAvailable = null;
		switch (cmdChoice)
		{
			case 0: // Subclass change menu
			{
				html.setFile(player, getSubClassMenu(player.getRace()));
				break;
			}
			case 1: // Add Subclass - Initial
			{
				// Avoid giving player an option to add a new sub class, if they have max sub-classes already.
				if (player.getTotalSubClasses() >= PlayerConfig.MAX_SUBCLASS)
				{
					html.setFile(player, getSubClassFail());
					break;
				}
				
				subsAvailable = getAvailableSubClasses(npc, player);
				if ((subsAvailable != null) && !subsAvailable.isEmpty())
				{
					html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_Add.htm");
					final StringBuilder content1 = new StringBuilder(200);
					for (PlayerClass subClass : subsAvailable)
					{
						content1.append("<a action=\"bypass Script GuildMaster Subclass 4 " + subClass.getId() + "\" msg=\"1268;" + ClassListData.getInstance().getClass(subClass.getId()).getClassName() + "\">" + ClassListData.getInstance().getClass(subClass.getId()).getClassName() + "</a><br>");
					}
					
					html.replace("%list%", content1.toString());
				}
				else
				{
					player.sendMessage("There are no sub classes available at this time.");
					return;
				}
				break;
			}
			case 2: // Change Class - Initial
			{
				if (player.getSubClasses().isEmpty())
				{
					html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_ChangeNo.htm");
				}
				else
				{
					final StringBuilder content2 = new StringBuilder(200);
					content2.append("<a action=\"bypass -h Script GuildMaster Subclass 5 0\">" + ClassListData.getInstance().getClass(player.getBaseClass()).getClassName() + "</a><br>");
					
					for (Iterator<SubClassHolder> subList = iterSubClasses(player); subList.hasNext();)
					{
						final SubClassHolder subClass = subList.next();
						content2.append("<a action=\"bypass -h Script GuildMaster Subclass 5 " + subClass.getClassIndex() + "\">" + ClassListData.getInstance().getClass(subClass.getId()).getClassName() + "</a><br>");
					}
					
					if (!content2.isEmpty())
					{
						html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_Change.htm");
						html.replace("%list%", content2.toString());
					}
					else
					{
						html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_ChangeNotFound.htm");
					}
				}
				break;
			}
			case 3: // Change/Cancel Subclass - Initial
			{
				if ((player.getSubClasses() == null) || player.getSubClasses().isEmpty())
				{
					html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_ModifyEmpty.htm");
					break;
				}
				
				// custom value
				if (player.getTotalSubClasses() > 3)
				{
					html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_ModifyCustom.htm");
					final StringBuilder content3 = new StringBuilder(200);
					int classIndex = 1;
					for (Iterator<SubClassHolder> subList = iterSubClasses(player); subList.hasNext();)
					{
						final SubClassHolder subClass = subList.next();
						content3.append("Sub-class " + classIndex++ + "<br><a action=\"bypass -h Script GuildMaster Subclass 6 " + subClass.getClassIndex() + "\">" + ClassListData.getInstance().getClass(subClass.getId()).getClassName() + "</a><br>");
					}
					
					html.replace("%list%", content3.toString());
				}
				else
				{
					// retail html contain only 3 subclasses
					html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_Modify.htm");
					if (player.getSubClasses().containsKey(1))
					{
						html.replace("%sub1%", ClassListData.getInstance().getClass(player.getSubClasses().get(1).getId()).getClassName());
					}
					else
					{
						html.replace("<a action=\"bypass Script GuildMaster Subclass 6 1\">%sub1%</a><br>", "");
					}
					
					if (player.getSubClasses().containsKey(2))
					{
						html.replace("%sub2%", ClassListData.getInstance().getClass(player.getSubClasses().get(2).getId()).getClassName());
					}
					else
					{
						html.replace("<a action=\"bypass Script GuildMaster Subclass 6 2\">%sub2%</a><br>", "");
					}
					
					if (player.getSubClasses().containsKey(3))
					{
						html.replace("%sub3%", ClassListData.getInstance().getClass(player.getSubClasses().get(3).getId()).getClassName());
					}
					else
					{
						html.replace("<a action=\"bypass Script GuildMaster Subclass 6 3\">%sub3%</a><br>", "");
					}
				}
				break;
			}
			case 4: // Add Subclass - Action (Subclass 4 x[x])
			{
				/**
				 * If the character is less than level 75 on any of their previously chosen classes then disallow them to change to their most recently added sub-class choice.
				 */
				if (!player.getClient().getFloodProtectors().canChangeSubclass())
				{
					return;
				}
				
				boolean allowAddition = true;
				if (player.getTotalSubClasses() >= PlayerConfig.MAX_SUBCLASS)
				{
					allowAddition = false;
				}
				
				if (player.getLevel() < 75)
				{
					allowAddition = false;
				}
				
				if (allowAddition && !player.getSubClasses().isEmpty())
				{
					for (Iterator<SubClassHolder> subList = iterSubClasses(player); subList.hasNext();)
					{
						final SubClassHolder subClass = subList.next();
						if (subClass.getLevel() < 75)
						{
							allowAddition = false;
							break;
						}
					}
				}
				
				/**
				 * If quest checking is enabled, verify if the character has completed the Mimir's Elixir (Path to Subclass) and Fate's Whisper (A Grade Weapon) quests by checking for instances of their unique reward items. If they both exist, remove both unique items and continue with adding the sub-class.
				 */
				if (allowAddition && !PlayerConfig.ALT_GAME_SUBCLASS_WITHOUT_QUESTS)
				{
					allowAddition = checkQuests(player);
				}
				
				if (allowAddition && isValidNewSubClass(player, paramOne))
				{
					if (!player.addSubClass(paramOne, player.getTotalSubClasses() + 1))
					{
						return;
					}
					
					player.setActiveClass(player.getTotalSubClasses());
					
					html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_AddOk.htm");
					player.sendPacket(SystemMessageId.THE_NEW_SUB_CLASS_HAS_BEEN_ADDED); // Subclass added.
				}
				else
				{
					html.setFile(player, getSubClassFail());
				}
				break;
			}
			case 5: // Change Class - Action
			{
				/**
				 * If the character is less than level 75 on any of their previously chosen classes then disallow them to change to their most recently added sub-class choice. Note: paramOne = classIndex
				 */
				if (!player.getClient().getFloodProtectors().canChangeSubclass())
				{
					return;
				}
				
				if (player.getClassIndex() == paramOne)
				{
					html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_Current.htm");
					break;
				}
				
				player.setActiveClass(paramOne);
				player.sendPacket(SystemMessageId.THE_TRANSFER_OF_SUB_CLASS_HAS_BEEN_COMPLETED); // Transfer completed.
				player.broadcastPacket(new MagicSkillUse(player, 5103, 1, 0, 0));
				return;
			}
			case 6: // Change/Cancel Subclass - Choice
			{
				// validity check
				if ((paramOne < 1) || (paramOne > PlayerConfig.MAX_SUBCLASS))
				{
					return;
				}
				
				subsAvailable = getAvailableSubClasses(npc, player);
				
				// another validity check
				if ((subsAvailable == null) || subsAvailable.isEmpty())
				{
					// TODO: Retail message
					player.sendMessage("There are no sub classes available at this time.");
					return;
				}
				
				final StringBuilder content6 = new StringBuilder(200);
				for (PlayerClass subClass : subsAvailable)
				{
					content6.append("<a action=\"bypass Script GuildMaster Subclass 7 " + paramOne + " " + subClass.getId() + "\" msg=\"1445;\">" + ClassListData.getInstance().getClass(subClass.getId()).getClassName() + "</a><br>");
				}
				
				switch (paramOne)
				{
					case 1:
					{
						html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_ModifyChoice1.htm");
						break;
					}
					case 2:
					{
						html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_ModifyChoice2.htm");
						break;
					}
					case 3:
					{
						html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_ModifyChoice3.htm");
						break;
					}
					default:
					{
						html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_ModifyChoice.htm");
					}
				}
				
				html.replace("%list%", content6.toString());
				break;
			}
			case 7: // Change Subclass - Action
			{
				/**
				 * Warning: the information about this subclass will be removed from the subclass list even if false!
				 */
				if (!player.getClient().getFloodProtectors().canChangeSubclass())
				{
					return;
				}
				
				if (!isValidNewSubClass(player, paramTwo))
				{
					return;
				}
				
				if (player.modifySubClass(paramOne, paramTwo))
				{
					player.abortCast();
					player.stopAllEffectsExceptThoseThatLastThroughDeath(); // all effects from old subclass stopped!
					player.stopAllEffectsNotStayOnSubclassChange();
					player.getCubicList().stopAll();
					player.setActiveClass(paramOne);
					
					html.setFile(player, "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_ModifyOk.htm");
					html.replace("%name%", ClassListData.getInstance().getClass(paramTwo).getClassName());
					player.sendPacket(SystemMessageId.THE_NEW_SUB_CLASS_HAS_BEEN_ADDED); // Subclass added.
					player.broadcastPacket(new MagicSkillUse(player, 5103, 1, 0, 0));
				}
				else
				{
					/**
					 * This isn't good! modifySubClass() removed subclass from memory we must update _classIndex! Else IndexOutOfBoundsException can turn up some place down the line along with other seemingly unrelated problems.
					 */
					player.setActiveClass(0); // Also updates _classIndex plus switching _classid to baseclass.
					player.sendMessage("The sub class could not be added, you have been reverted to your base class.");
					return;
				}
				break;
			}
		}
		
		html.replace("%objectId%", String.valueOf(npc.getObjectId()));
		player.sendPacket(html);
	}
	
	/**
	 * Returns the file path for the subclass selection menu.<br>
	 * This path is used to display the UI for choosing a new class.
	 * @param race The {@code Race} of the character.
	 * @return A {@code String} representing the HTML path.
	 */
	private String getSubClassMenu(Race race)
	{
		return "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass.htm";
	}
	
	/**
	 * Returns the file path for the subclass failure message.<br>
	 * This is used when a player fails to change their subclass.
	 * @return The {@code String} path to the HTML template.
	 */
	private String getSubClassFail()
	{
		return "data/scripts/ai/others/VillageMaster/GuildMaster/SubClass_Fail.htm";
	}
	
	/**
	 * Verifies if a {@code Player} is allowed to access sub-classes.<br>
	 * Noble players are granted immediate access.<br>
	 * Non-noble players must complete specific quests.
	 * @param player The {@code Player} to check.
	 * @return {@code true} if the requirements are met, {@code false} otherwise.
	 */
	private boolean checkQuests(Player player)
	{
		// Noble players can add Sub-Classes without quests.
		if (player.isNoble())
		{
			return true;
		}
		
		QuestState qs = player.getQuestState("Q00234_FatesWhisper");
		if ((qs == null) || !qs.isCompleted())
		{
			return false;
		}
		
		qs = player.getQuestState("Q00235_MimirsElixir");
		if ((qs == null) || !qs.isCompleted())
		{
			return false;
		}
		
		return true;
	}
	
	/**
	 * Retrieves the race of the village master.<br>
	 * This method fetches the race from the NPC template.
	 * @param npc the guild master
	 * @return the {@code Race} of the village master.
	 */
	private Race getVillageMasterRace(Npc npc)
	{
		return npc.getTemplate().getRace();
	}
	
	/**
	 * Determines the teaching class type for this village master.<br>
	 * It checks if the instance is a {@code VillageMasterPriest}, {@code VillageMasterMystic}, or a default fighter.
	 * @param npc the guild master
	 * @return The {@code ClassType} associated with this village master.
	 */
	private ClassType getVillageMasterTeachType(Npc npc)
	{
		if (PRIEST_MASTERS.contains(npc.getId()))
		{
			return ClassType.PRIEST;
		}
		
		if (MYSTIC_MASTERS.contains(npc.getId()))
		{
			return ClassType.MYSTIC;
		}
		
		return ClassType.FIGTHER;
	}
	
	/**
	 * Determines which subclasses a player is eligible to choose.<br>
	 * This method filters out already selected classes and handles restrictions based on the base class.<br>
	 * It also applies race-based limitations depending on the village master's type.
	 * @param npc the guild master
	 * @param player The {@code Player} object used to check current status and requirements.
	 * @return A {@code Set} of available {@code PlayerClass} options for the player.
	 */
	private Set<PlayerClass> getAvailableSubClasses(Npc npc, Player player)
	{
		final Set<PlayerClass> availSubs = getSubclasses(player, player.getBaseClass());
		final Race npcRace = getVillageMasterRace(npc);
		final ClassType npcTeachType = getVillageMasterTeachType(npc);
		boolean everywhereEnabled = PlayerConfig.ALT_GAME_SUBCLASS_EVERYWHERE;
		
		if (availSubs != null)
		{
			// Create a copy of the set to avoid ConcurrentModificationException.
			final Set<PlayerClass> copySubs = new HashSet<>(availSubs);
			for (PlayerClass availSub : copySubs)
			{
				// Remove subclasses already chosen by the player.
				for (SubClassHolder subClass : player.getSubClasses().values())
				{
					if (subClass.getId() == availSub.ordinal())
					{
						availSubs.remove(availSub);
						break;
					}
				}
				
				// Remove subclasses unavailable due to previous choices or base class.
				final Iterator<SubClassHolder> subListIterator = iterSubClasses(player);
				while (subListIterator.hasNext())
				{
					final SubClassHolder prevSubClass = subListIterator.next();
					int subClassId = prevSubClass.getId();
					if (subClassId >= 88)
					{
						subClassId = PlayerClass.getPlayerClass(subClassId).getParent().getId();
					}
					
					final int availSubOrdinal = availSub.ordinal();
					if ((availSubOrdinal == subClassId) || (availSubOrdinal == player.getBaseClass()))
					{
						availSubs.remove(availSub);
						break;
					}
				}
				
				// Check if subclass restrictions based on race should be applied everywhere.
				if (!everywhereEnabled)
				{
					// Apply race restrictions based on the village master's race.
					if (((npcRace == Race.HUMAN) || (npcRace == Race.ELF)))
					{
						// If the master is human or light elf, ensure that fighter-type masters only teach fighter classes, and priest-type masters only teach priest classes etc.
						if (!availSub.isOfType(npcTeachType) || (!availSub.isOfRace(Race.HUMAN) && !availSub.isOfRace(Race.ELF)))
						{
							availSubs.remove(availSub);
						}
					}
					else if ((npcRace != Race.HUMAN) && (npcRace != Race.ELF) && !availSub.isOfRace(npcRace))
					{
						// If the master is not human and not light elf, then remove any classes not of the same race as the master.
						availSubs.remove(availSub);
					}
				}
			}
		}
		
		return availSubs;
	}
	
	/**
	 * Retrieves the list of available subclasses for a specific class ID.<br>
	 * This method filters out classes based on race restrictions and current player status.<br>
	 * It ensures that the returned set contains only valid options for the given {@code Player}.
	 * @param player The {@code Player} object to check for requirements.
	 * @param classId The unique identifier of the base class.
	 * @return A {@code Set} of available {@code PlayerClass} subclasses.
	 */
	private Set<PlayerClass> getSubclasses(Player player, int classId)
	{
		Set<PlayerClass> subclasses = null;
		final PlayerClass pClass = PlayerClass.getPlayerClass(classId);
		if (CategoryData.getInstance().isInCategory(CategoryType.THIRD_CLASS_GROUP, classId) || (CategoryData.getInstance().isInCategory(CategoryType.FOURTH_CLASS_GROUP, classId)))
		{
			subclasses = EnumSet.copyOf(MAIN_SUBCLASS_SET);
			subclasses.remove(pClass);
			
			final Race playerRace = player.getRace();
			if (playerRace == Race.ELF)
			{
				for (PlayerClass cid : PlayerClass.values())
				{
					if (cid.getRace() == Race.DARK_ELF)
					{
						subclasses.remove(cid);
					}
				}
			}
			else if (playerRace == Race.DARK_ELF)
			{
				for (PlayerClass cid : PlayerClass.values())
				{
					if (cid.getRace() == Race.ELF)
					{
						subclasses.remove(cid);
					}
				}
			}
			
			final Set<PlayerClass> unavailableClasses = SUBCLASS_SET_MAP.get(pClass);
			if (unavailableClasses != null)
			{
				subclasses.removeAll(unavailableClasses);
			}
		}
		
		if (subclasses != null)
		{
			final PlayerClass currClassId = player.getPlayerClass();
			for (PlayerClass tempClass : subclasses)
			{
				if (currClassId.equalsOrChildOf(tempClass))
				{
					subclasses.remove(tempClass);
				}
			}
		}
		
		return subclasses;
	}
	
	/**
	 * Checks if a player can transition to a specific subclass.<br>
	 * It verifies that the new class is not already owned by the player.<br>
	 * It also ensures the player meets the requirements for the base class.
	 * @param player The {@code Player} object to check.
	 * @param classId The unique identifier of the target subclass.
	 * @return {@code true} if the transition is valid, otherwise {@code false}.
	 */
	private boolean isValidNewSubClass(Player player, int classId)
	{
		final PlayerClass cid = PlayerClass.getPlayerClass(classId);
		SubClassHolder sub;
		PlayerClass subClassId;
		for (Iterator<SubClassHolder> subList = iterSubClasses(player); subList.hasNext();)
		{
			sub = subList.next();
			subClassId = PlayerClass.getPlayerClass(sub.getId());
			if (subClassId.equalsOrChildOf(cid))
			{
				return false;
			}
		}
		
		// Get player base class.
		final int currentBaseId = player.getBaseClass();
		final PlayerClass baseCID = PlayerClass.getPlayerClass(currentBaseId);
		
		// We need 2nd occupation ID.
		final int baseClassId;
		if (baseCID.level() > 2)
		{
			baseClassId = baseCID.getParent().getId();
		}
		else
		{
			baseClassId = currentBaseId;
		}
		
		final Set<PlayerClass> availSubs = getSubclasses(player, baseClassId);
		if ((availSubs == null) || availSubs.isEmpty())
		{
			return false;
		}
		
		boolean found = false;
		for (PlayerClass pclass : availSubs)
		{
			if (pclass.getId() == classId)
			{
				found = true;
				break;
			}
		}
		
		return found;
	}
	
	/**
	 * Retrieves an iterator for the sub-classes of a specific player.<br>
	 * This method provides access to all {@code SubClassHolder} objects associated with the {@code Player}.
	 * @param player The {@code Player} whose sub-classes are being retrieved.
	 * @return An {@code Iterator} containing the {@code SubClassHolder} values.
	 */
	private static Iterator<SubClassHolder> iterSubClasses(Player player)
	{
		return player.getSubClasses().values().iterator();
	}
	
	public static void main(String[] args)
	{
		new GuildMaster();
	}
}
