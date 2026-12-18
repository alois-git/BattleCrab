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
package ai.areas.MonasteryOfSilence;

import java.util.ArrayList;
import java.util.List;

import org.l2jmobius.commons.util.Rnd;
import org.l2jmobius.gameserver.data.xml.SkillData;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Attackable;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Playable;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.entity.actor.instance.Pet;
import org.l2jmobius.gameserver.mechanics.effects.EffectType;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.network.enums.ChatType;
import org.l2jmobius.gameserver.network.serverpackets.NpcSay;
import org.l2jmobius.gameserver.util.ArrayUtil;
import org.l2jmobius.gameserver.util.LocationUtil;

/**
 * Handles the artificial intelligence for the Monastery of Silence area.<br>
 * This {@code MonasteryOfSilence} class manages specific behaviors and scripts for NPCs within this zone.
 */
public class MonasteryOfSilence extends Script
{
	static final int[] mobs1 =
	{
		22124,
		22125,
		22126,
		22127,
		22129
	};
	static final int[] mobs2 =
	{
		22134,
		22135
	};
	static final String[] text =
	{
		"You cannot carry a weapon without authorization!",
		"name, why would you choose the path of darkness?!",
		"name! How dare you defy the will of Einhasad!"
	};
	
	/**
	 * Private constructor for the {@code MonasteryOfSilence} class.<br>
	 * This prevents other classes from creating new instances of this script.
	 */
	private MonasteryOfSilence()
	{
		addNpcHateId(mobs1);
		addNpcHateId(mobs2);
		addAggroRangeEnterId(mobs1);
		addAggroRangeEnterId(mobs2);
		addSkillSeeId(mobs1);
		addSkillSeeId(mobs2);
		addSpellFinishedId(mobs1);
		addSpellFinishedId(mobs2);
		addSpawnId(mobs1);
		addSpawnId(mobs2);
	}
	
	/**
	 * Determines if an {@code Attackable} mob should target a {@code Player}.<br>
	 * This check returns {@code true} only if the player is currently holding a weapon.
	 * @param mob The {@code Attackable} entity that might become hostile.
	 * @param player The {@code Player} being checked for hostility.
	 * @param isSummon Indicates if the action involves a summon.
	 * @return {@code true} if the player has an active weapon, otherwise {@code false}.
	 */
	@Override
	public boolean onNpcHate(Attackable mob, Player player, boolean isSummon)
	{
		return player.getActiveWeaponInstance() != null;
	}
	
	/**
	 * Handles logic when a {@code Player} enters the aggro range of an {@code Npc}.<br>
	 * This method checks if the player is using a weapon and triggers specific skills.<br>
	 * It also handles dialogue for unauthorized weapons and updates attack desires.
	 * @param npc The {@code Npc} that has detected the player.
	 * @param player The {@code Player} who entered the aggro range.
	 * @param isSummon Indicates if the action involves a summon.
	 */
	@Override
	public void onAggroRangeEnter(Npc npc, Player player, boolean isSummon)
	{
		final int npcId = npc.getId();
		if (ArrayUtil.contains(mobs1, npcId) && !npc.isInCombat() && (npc.getTarget() == null))
		{
			if (player.getActiveWeaponInstance() != null)
			{
				npc.setTarget(player);
				npc.broadcastPacket(new NpcSay(npc.getObjectId(), ChatType.GENERAL, npcId, text[0]));
				switch (npcId)
				{
					case 22124:
					case 22126:
					{
						final Skill skill = SkillData.getInstance().getSkill(4589, 8);
						npc.doCast(skill);
						break;
					}
					default:
					{
						npc.setRunning();
						npc.asAttackable().addDamageHate(player, 0, 999);
						npc.getAI().setIntentionAttack(player);
						break;
					}
				}
			}
			// else if (npc.asAttackable().getMostHated() == null)
			// {
			// return;
			// }
		}
	}
	
	/**
	 * Handles the logic when an {@code Npc} sees a skill used by a {@code Player}.<br>
	 * This method checks if specific mobs are targeted by aggression skills.<br>
	 * If triggered, the {@code Npc} will speak and attack the {@code caster}.
	 * @param npc The {@code Npc} that is reacting to the skill.
	 * @param caster The {@code Player} who cast the skill.
	 * @param skill The {@code Skill} object being used.
	 * @param targets A list of {@code WorldObject} items targeted by the skill.
	 * @param isSummon A boolean indicating if the skill was cast on a summon.
	 */
	@Override
	public void onSkillSee(Npc npc, Player caster, Skill skill, List<WorldObject> targets, boolean isSummon)
	{
		if (ArrayUtil.contains(mobs2, npc.getId()))
		{
			if (skill.hasEffectType(EffectType.AGGRESSION) && !targets.isEmpty())
			{
				for (WorldObject obj : targets)
				{
					if (obj.equals(npc))
					{
						final String name = caster.getName();
						npc.broadcastPacket(new NpcSay(npc.getObjectId(), ChatType.GENERAL, npc.getId(), text[Rnd.get(2) + 1].replace("name", name)));
						npc.asAttackable().addDamageHate(caster, 0, 999);
						npc.getAI().setIntentionAttack(caster);
						break;
					}
				}
			}
		}
	}
	
	/**
	 * This method is called when a spell finishes casting.<br>
	 * It checks if the {@code Npc} belongs to a specific group and reacts to a specific skill.<br>
	 * If conditions are met, the {@code Npc} will start running and attack the {@code Player}.
	 * @param npc The {@code Npc} that cast the spell.
	 * @param player The {@code Player} who was targeted by the spell.
	 * @param skill The {@code Skill} that was just completed.
	 */
	@Override
	public void onSpellFinished(Npc npc, Player player, Skill skill)
	{
		if (ArrayUtil.contains(mobs1, npc.getId()) && (skill.getId() == 4589))
		{
			npc.setRunning();
			npc.asAttackable().addDamageHate(player, 0, 999);
			npc.getAI().setIntentionAttack(player);
		}
	}
	
	/**
	 * This method is called when an {@code Npc} spawns.<br>
	 * It checks if the NPC belongs to a specific group of mobs.<br>
	 * If so, it identifies nearby players or pets carrying weapons.<br>
	 * The NPC will then target them and perform specific actions like casting skills or attacking.
	 * @param npc The {@code Npc} instance that was just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		final int npcId = npc.getId();
		if (ArrayUtil.contains(mobs1, npcId))
		{
			final List<Playable> result = new ArrayList<>();
			World.forEachVisibleObject(npc, WorldObject.class, obj ->
			{
				if ((obj instanceof Player) || (obj instanceof Pet))
				{
					if (LocationUtil.checkIfInRange(npc.getAggroRange(), npc, obj, true) && !obj.asCreature().isDead())
					{
						result.add(obj.asPlayable());
					}
				}
			});
			
			if (!result.isEmpty())
			{
				for (Playable obj : result)
				{
					final Playable target = obj instanceof Player ? obj : obj.asSummon().getOwner();
					if ((target.getActiveWeaponInstance() != null) && !npc.isInCombat() && (npc.getTarget() == null))
					{
						npc.setTarget(target);
						npc.broadcastPacket(new NpcSay(npc.getObjectId(), ChatType.GENERAL, npcId, text[0]));
						switch (npcId)
						{
							case 22124:
							case 22126:
							case 22127:
							{
								final Skill skill = SkillData.getInstance().getSkill(4589, 8);
								npc.doCast(skill);
								break;
							}
							default:
							{
								npc.setRunning();
								npc.asAttackable().addDamageHate(target, 0, 999);
								npc.getAI().setIntentionAttack(target);
								break;
							}
						}
					}
				}
			}
		}
	}
	
	/**
	 * This is the entry point for the {@code MonasteryOfSilence} class.<br>
	 * It initializes a new instance of the script to start the AI logic.
	 * @param args Command line arguments passed to the program.
	 */
	public static void main(String[] args)
	{
		new MonasteryOfSilence();
	}
}
