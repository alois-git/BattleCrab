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
package quests.Q00421_LittleWingsBigAdventure;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.util.logging.Level;

import org.l2jmobius.commons.database.DatabaseFactory;
import org.l2jmobius.gameserver.data.holders.PetLevelData;
import org.l2jmobius.gameserver.data.xml.PetData;
import org.l2jmobius.gameserver.data.xml.SkillData;
import org.l2jmobius.gameserver.entity.actor.Attackable;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.Summon;
import org.l2jmobius.gameserver.entity.actor.instance.Monster;
import org.l2jmobius.gameserver.entity.item.enums.ItemProcessType;
import org.l2jmobius.gameserver.entity.item.instance.Item;
import org.l2jmobius.gameserver.mechanics.script.Quest;
import org.l2jmobius.gameserver.mechanics.script.QuestSound;
import org.l2jmobius.gameserver.mechanics.script.QuestState;
import org.l2jmobius.gameserver.mechanics.script.State;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.util.MathUtil;

/**
 * Little Wing's Big Adventure (421)
 */
public class Q00421_LittleWingsBigAdventure extends Quest
{
	// NPCs
	private static final int CRONOS = 30610;
	private static final int MIMYU = 30747;
	
	// Monsters
	private static final int TREE_OF_WIND = 27185;
	private static final int TREE_OF_ABYSS = 27188;
	private static final int SOUL_OF_TREE_GUARDIAN = 27189;
	
	// Item
	private static final int FAIRY_LEAF = 4325;
	
	// Skills
	private static final int CURSE_OF_MYMYU = 4167;
	private static final int DRYAD_ROOT = 1201;
	private static final int VENOMOUS_POISON = 4243;
	
	// Trees of wind, star, twilight and abyss
	private static final int[] MIN_HITS =
	{
		270,
		400,
		150,
		270
	};
	private static final int[] LEAF_CHANCES =
	{
		3,
		2,
		2,
		2
	};
	private static final String[] DRUNK_MESSAGES =
	{
		"Hey, you've already drunk the essence of wind!",
		"Hey, you've already drunk the essence of a star!",
		"Hey, you've already drunk the essence of dusk!",
		"Hey, you've already drunk the essence of the abyss!"
	};
	
	public Q00421_LittleWingsBigAdventure()
	{
		super(421, "Little Wing's Big Adventure");
		registerQuestItems(FAIRY_LEAF);
		addStartNpc(CRONOS);
		addTalkId(CRONOS, MIMYU);
		addAttackId(27185, 27186, 27187, 27188);
		addKillId(27185, 27186, 27187, 27188);
	}
	
	@Override
	public String onEvent(String event, Npc npc, Player player)
	{
		String htmltext = event;
		final QuestState st = getQuestState(player, false);
		if (st == null)
		{
			return htmltext;
		}
		
		switch (event)
		{
			case "30610-06.htm":
			{
				if ((getQuestItemsCount(player, 3500) + getQuestItemsCount(player, 3501) + getQuestItemsCount(player, 3502)) == 1)
				{
					// Find the level of the flute.
					for (int i = 3500; i < 3503; i++)
					{
						final Item item = player.getInventory().getItemByItemId(i);
						if ((item != null) && (item.getEnchantLevel() >= 55))
						{
							st.startQuest();
							st.set("iCond", "1");
							st.set("summonOid", String.valueOf(item.getObjectId()));
							return "30610-05.htm";
						}
					}
				}
				
				// Exit quest if you got more than one flute, or the flute level doesn't meat requirements.
				st.exitQuest(true);
				break;
			}
			case "30747-02.htm":
			{
				final Summon summon = player.getSummon();
				if (summon != null)
				{
					htmltext = (summon.getControlObjectId() == st.getInt("summonOid")) ? "30747-04.htm" : "30747-03.htm";
				}
				break;
			}
			case "30747-05.htm":
			{
				final Summon summon = player.getSummon();
				if ((summon == null) || (summon.getControlObjectId() != st.getInt("summonOid")))
				{
					htmltext = "30747-06.htm";
				}
				else
				{
					st.setCond(2, true);
					st.set("iCond", "3");
					giveItems(player, FAIRY_LEAF, 4);
				}
				break;
			}
		}
		
		return htmltext;
	}
	
	@Override
	public String onTalk(Npc npc, Player player)
	{
		String htmltext = getNoQuestMsg(player);
		final QuestState st = getQuestState(player, true);
		
		switch (st.getState())
		{
			case State.CREATED:
			{
				// Wrong level.
				if (player.getLevel() < 45)
				{
					htmltext = "30610-01.htm";
				}
				else if ((getQuestItemsCount(player, 3500) + getQuestItemsCount(player, 3501) + getQuestItemsCount(player, 3502)) != 1)
				{
					htmltext = "30610-02.htm";
				}
				else
				{
					// Find the level of the hatchling.
					for (int i = 3500; i < 3503; i++)
					{
						final Item item = player.getInventory().getItemByItemId(i);
						if ((item != null) && (item.getEnchantLevel() >= 55))
						{
							return "30610-04.htm";
						}
					}
					
					// Invalid level.
					htmltext = "30610-03.htm";
				}
				break;
			}
			case State.STARTED:
			{
				switch (npc.getId())
				{
					case CRONOS:
					{
						htmltext = "30610-07.htm";
						break;
					}
					case MIMYU:
					{
						final int id = st.getInt("iCond");
						if (id == 1)
						{
							htmltext = "30747-01.htm";
							st.set("iCond", "2");
						}
						else if (id == 2)
						{
							final Summon summon = player.getSummon();
							htmltext = (summon != null) ? ((summon.getControlObjectId() == st.getInt("summonOid")) ? "30747-04.htm" : "30747-03.htm") : "30747-02.htm";
						}
						else if (id == 3)
						{
							htmltext = "30747-07.htm";
						}
						else if ((id > 3) && (id < 63))
						{
							htmltext = "30747-11.htm";
						}
						else if (id == 63) // Did all trees, no more leaves.
						{
							final Summon summon = player.getSummon();
							if (summon == null)
							{
								return "30747-12.htm";
							}
							
							if (summon.getControlObjectId() != st.getInt("summonOid"))
							{
								return "30747-14.htm";
							}
							
							htmltext = "30747-13.htm";
							st.set("iCond", "100");
						}
						else if (id == 100) // Spoke with the Fairy.
						{
							final Summon summon = player.getSummon();
							if ((summon != null) && (summon.getControlObjectId() == st.getInt("summonOid")))
							{
								return "30747-15.htm";
							}
							
							if ((getQuestItemsCount(player, 3500) + getQuestItemsCount(player, 3501) + getQuestItemsCount(player, 3502)) > 1)
							{
								return "30747-17.htm";
							}
							
							for (int i = 3500; i < 3503; i++)
							{
								final Item item = player.getInventory().getItemByItemId(i);
								if ((item != null) && (item.getObjectId() == st.getInt("summonOid")))
								{
									// The strider takes over the hatchling's pet record, keeping its name, level and experience.
									final int level = item.getEnchantLevel();
									final Item bugle = player.addItem(ItemProcessType.QUEST, i + 922, 1, level, npc, true);
									final PetLevelData striderData = PetData.getInstance().getPetLevelData(PetData.getInstance().getPetDataHolderByItemId(i + 922).getNpcId(), level);
									if ((bugle != null) && (striderData != null))
									{
										try (Connection con = DatabaseFactory.getConnection();
											PreparedStatement ps = con.prepareStatement("UPDATE pets SET item_obj_id=?, curHp=?, curMp=?, fed=? WHERE item_obj_id=?"))
										{
											ps.setInt(1, bugle.getObjectId());
											ps.setDouble(2, striderData.getPetMaxHP());
											ps.setDouble(3, striderData.getPetMaxMP());
											ps.setInt(4, striderData.getPetMaxFeed());
											ps.setInt(5, item.getObjectId());
											ps.execute();
										}
										catch (Exception e)
										{
											LOGGER.log(Level.WARNING, "Could not pass the hatchling record of " + player + " to the strider: " + e.getMessage(), e);
										}
									}
									
									takeItems(player, i, 1);
									st.exitQuest(true, true);
									return "30747-16.htm";
								}
							}
							
							// Curse if the registered objectId is the wrong one (switch flutes).
							htmltext = "30747-18.htm";
							npc.setTarget(player);
							npc.doCast(SkillData.getInstance().getSkill(CURSE_OF_MYMYU, 1));
						}
						break;
					}
				}
				break;
			}
		}
		
		return htmltext;
	}
	
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isPet)
	{
		// Minions scream no matter current quest state.
		if (npc.asMonster().hasMinions())
		{
			for (Monster ghost : npc.asMonster().getMinionList().getSpawnedMinions())
			{
				if (!ghost.isDead() && (getRandom(100) < 1))
				{
					ghost.broadcastSay(ChatType.GENERAL, "We must protect the fairy tree!");
				}
			}
		}
		
		final QuestState st = getQuestState(attacker, false);
		if ((st != null) && st.isCond(2))
		{
			if (isPet)
			{
				final int index = npc.getId() - TREE_OF_WIND;
				final int idMask = (int) MathUtil.pow(2, (npc.getId() - 27182) - 1);
				final int iCond = st.getInt("iCond");
				if ((iCond | idMask) != iCond)
				{
					// The tree counts the hits of the right hatchling, the leaf can only be given past its threshold.
					if (attacker.getSummon().getControlObjectId() == st.getInt("summonOid"))
					{
						final int hits = st.getInt("hits") + 1;
						st.set("hits", String.valueOf(hits));
						if (hits < MIN_HITS[index])
						{
							if ((npc.getId() == TREE_OF_ABYSS) && (getRandom(100) < 2))
							{
								npc.setTarget(attacker);
								npc.doCast(SkillData.getInstance().getSkill(DRYAD_ROOT, 33));
							}
						}
						else if ((getRandom(100) < LEAF_CHANCES[index]) && hasQuestItems(attacker, FAIRY_LEAF))
						{
							st.set("iCond", String.valueOf(iCond | idMask));
							st.unset("hits");
							npc.broadcastSay(ChatType.GENERAL, "Give me a Fairy Leaf...!");
							takeItems(attacker, FAIRY_LEAF, 1);
							
							// Four leafs have been used ; update quest state.
							if (st.getInt("iCond") == 63)
							{
								st.setCond(3, true);
							}
							else
							{
								playSound(attacker, QuestSound.ITEMSOUND_QUEST_MIDDLE);
							}
						}
					}
				}
				else
				{
					switch (getRandom(3))
					{
						case 0:
						{
							npc.broadcastSay(ChatType.GENERAL, "Why do you bother me again?");
							break;
						}
						case 1:
						{
							npc.broadcastSay(ChatType.GENERAL, DRUNK_MESSAGES[index]);
							break;
						}
						default:
						{
							npc.broadcastSay(ChatType.GENERAL, "Leave now, before you incur the wrath of the guardian ghost...");
							break;
						}
					}
				}
			}
			else if (getRandom(100) < 30)
			{
				npc.setTarget(attacker);
				npc.doCast(SkillData.getInstance().getSkill(VENOMOUS_POISON, 1));
			}
		}
		else if ((npc.getCurrentHp() < (npc.getMaxHp() * 0.67)) && (getRandom(100) < 30))
		{
			npc.setTarget(attacker);
			npc.doCast(SkillData.getInstance().getSkill(VENOMOUS_POISON, 1));
		}
	}
	
	@Override
	public void onKill(Npc npc, Player killer, boolean isPet)
	{
		final Creature originalKiller = isPet ? killer.getSummon() : killer;
		
		// Spawn 20 ghosts attacking the killer, the first one poisons it.
		for (int i = 0; i < 20; i++)
		{
			final Attackable newNpc = addSpawn(SOUL_OF_TREE_GUARDIAN, npc.getX(), npc.getY(), npc.getZ(), getRandom(65536), true, 300000).asAttackable();
			newNpc.setRunning();
			newNpc.addDamageHate(originalKiller, 0, 999);
			if (i == 0)
			{
				newNpc.setTarget(originalKiller);
				newNpc.doCast(SkillData.getInstance().getSkill(VENOMOUS_POISON, 1));
			}
			
			newNpc.getAI().setIntentionAttack(originalKiller);
		}
	}
}
