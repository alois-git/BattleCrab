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
package ai.areas.PrimevalIsle;

import java.util.List;

import org.l2jmobius.gameserver.entity.Location;
import org.l2jmobius.gameserver.entity.World;
import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Attackable;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Playable;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.geoengine.GeoEngine;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.holders.SkillHolder;
import org.l2jmobius.gameserver.util.ArrayUtil;
import org.l2jmobius.gameserver.util.LocationUtil;

/**
 * This class handles the artificial intelligence for the {@code PrimevalIsle} area.<br>
 * It defines specific behaviors and scripts for NPCs within this region.
 * @author St3eT, Mobius
 */
public class PrimevalIsle extends Script
{
	// NPC
	private static final int EGG = 18344; // Ancient Egg
	private static final int ORNIT = 22202; // Ornithomimus 22742
	private static final int DEINO = 22205; // Deinonychus 22743
	private static final int[] SPRIGNANT =
	{
		18345, // Sprigant (Anesthesia)
		18346, // Sprigant (Deadly Poison)
	};
	private static final int[] MONSTERS =
	{
		22196, // Velociraptor
		22198, // Velociraptor
		22200, // Ornithomimus
		22202, // Ornithomimus
		22203, // Deinonychus
		22205, // Deinonychus
		22208, // Pachycephalosaurus
		22210, // Pachycephalosaurus
		22211, // Wild Strider
		22213, // Wild Strider
		22223, // Velociraptor
		22224, // Ornithomimus
		22225, // Deinonychus
		22226, // Pachycephalosaurus
		22227, // Wild Strider
		// Ornithomimus (22742) and Deinonychus (22743).
	};
	private static final int[] TREX =
	{
		22215, // Tyrannosaurus
		22216, // Tyrannosaurus
		22217, // Tyrannosaurus
	};
	private static final int[] VEGETABLE =
	{
		22200, // Ornithomimus
		22201, // Ornithomimus
		22202, // Ornithomimus
		22203, // Deinonychus
		22204, // Deinonychus
		22205, // Deinonychus
		22224, // Ornithomimus
		22225, // Deinonychus
	};
	
	// Skill
	private static final SkillHolder ANESTHESIA = new SkillHolder(5085, 1); // Anesthesia
	private static final SkillHolder DEADLY_POISON = new SkillHolder(5086, 1); // Deadly Poison
	private static final SkillHolder SELF_BUFF = new SkillHolder(5080, 1); // NPC Mighty Haste
	private static final SkillHolder BLOW_SILENCE = new SkillHolder(5081, 4); // Silence
	private static final SkillHolder DD_TRICK = new SkillHolder(5082, 4); // NPC Spinning, Slashing Trick
	private static final SkillHolder STUN_TRICK = new SkillHolder(5083, 4); // Shock
	private static final SkillHolder TRAP_DISPLAY = new SkillHolder(7037, 1); // Display - Tyrannosaurus Capture
	// Capture skills: Kabokula, Tapirawa and Shabonoba.
	private static final int[] TRAP_SKILLS =
	{
		3626,
		3627,
		3628,
	};
	
	/**
	 * Initializes the {@code PrimevalIsle} script.<br>
	 * Registers all necessary spawn IDs and event handlers.<br>
	 * Sets up behaviors for monsters, items, and creatures.
	 */
	private PrimevalIsle()
	{
		addSpawnId(TREX);
		addSpawnId(SPRIGNANT);
		addSpawnId(MONSTERS);
		addAttackId(EGG);
		addAttackId(TREX);
		addAttackId(MONSTERS);
		addKillId(EGG, DEINO, ORNIT);
		addCreatureSeeId(TREX);
		addCreatureSeeId(MONSTERS);
		addSkillSeeId(TREX);
	}
	
	/**
	 * Handles specific script events for the Primeval Isle area.<br>
	 * This method processes logic for skills, despawns, and combat behaviors.
	 * @param event The name of the event to trigger.
	 * @param npc The {@code Npc} instance involved in the event.
	 * @param player The {@code Player} instance involved in the event.
	 */
	@Override
	public void onTimerEvent(String event, Npc npc, Player player)
	{
		switch (event)
		{
			case "USE_SKILL":
			{
				if ((npc != null) && !npc.isDead())
				{
					npc.doCast((npc.getId() == SPRIGNANT[0] ? ANESTHESIA.getSkill() : DEADLY_POISON.getSkill()));
					startScriptTimer("USE_SKILL", 15000, npc);
				}
				break;
			}
			case "GHOST_DESPAWN":
			{
				if ((npc != null) && !npc.isDead())
				{
					if (!npc.isInCombat())
					{
						npc.deleteMe();
					}
					else
					{
						startScriptTimer("GHOST_DESPAWN", 1800000, npc);
					}
				}
				break;
			}
		}
	}
	
	/**
	 * Handles the logic when an {@code Npc} sees a {@code Creature}.<br>
	 * This method determines if the {@code Npc} should attack, flee, or use skills.<br>
	 * It checks specific conditions based on the IDs of both entities.
	 * @param npc The {@code Npc} that has spotted the creature.
	 * @param creature The {@code Creature} that was seen by the {@code Npc}.
	 */
	@Override
	public void onCreatureSee(Npc npc, Creature creature)
	{
		final int npcId = npc.getId();
		if (ArrayUtil.contains(MONSTERS, npcId))
		{
			if (creature.isPlayer())
			{
				final Attackable mob = npc.asAttackable();
				final int ag_type = npc.getTemplate().getParameters().getInt("ag_type", 0);
				final int probPhysicalSpecial1 = npc.getTemplate().getParameters().getInt("ProbPhysicalSpecial1", 0);
				final int probPhysicalSpecial2 = npc.getTemplate().getParameters().getInt("ProbPhysicalSpecial2", 0);
				final SkillHolder physicalSpecial1 = npc.getTemplate().getParameters().getObject("PhysicalSpecial1", SkillHolder.class);
				final SkillHolder physicalSpecial2 = npc.getTemplate().getParameters().getObject("PhysicalSpecial2", SkillHolder.class);
				
				if (((getRandom(100) < 30) && (npcId == DEINO)) || ((npcId == ORNIT) && npc.isScriptValue(0)))
				{
					mob.clearAggroList();
					npc.setScriptValue(1);
					npc.setRunning();
					
					final int distance = 3000;
					final int heading = LocationUtil.calculateHeadingFrom(creature, npc);
					final double angle = LocationUtil.convertHeadingToDegree(heading);
					final double radian = Math.toRadians(angle);
					final double sin = Math.sin(radian);
					final double cos = Math.cos(radian);
					final int x = (int) (npc.getX() + (cos * distance));
					final int y = (int) (npc.getY() + (sin * distance));
					final int z = npc.getZ();
					final Location loc = GeoEngine.getInstance().getValidLocation(x, y, z, x, y, z, npc.getInstanceWorld());
					npc.getAI().setIntentionMoveTo(loc);
				}
				else if (ag_type == 1)
				{
					if (getRandom(100) <= (probPhysicalSpecial1 * npc.getVariables().getInt("SKILL_MULTIPLER")))
					{
						if (!npc.isSkillDisabled(physicalSpecial1.getSkill()))
						{
							npc.setTarget(creature);
							npc.doCast(physicalSpecial1.getSkill());
						}
					}
					else if ((getRandom(100) <= (probPhysicalSpecial2 * npc.getVariables().getInt("SKILL_MULTIPLER"))) && !npc.isSkillDisabled(physicalSpecial2.getSkill()))
					{
						npc.setTarget(creature);
						npc.doCast(physicalSpecial2.getSkill());
					}
				}
			}
		}
		else if (ArrayUtil.contains(VEGETABLE, creature.getId()))
		{
			npc.setTarget(creature);
			npc.setRunning();
			npc.getAI().setIntentionAttack(creature);
		}
	}
	
	/**
	 * A capture skill on a Tyrannosaurus makes it display half of the time, lowering its attack and defense and holding it in place.
	 * @param npc The {@code Npc} that sees the skill.
	 * @param caster The {@code Player} casting the skill.
	 * @param skill The {@code Skill} being cast.
	 * @param targets The targets of the skill.
	 * @param isSummon Whether the skill was cast by a summon.
	 */
	@Override
	public void onSkillSee(Npc npc, Player caster, Skill skill, List<WorldObject> targets, boolean isSummon)
	{
		if (targets.contains(npc) && ArrayUtil.contains(TRAP_SKILLS, skill.getId()) && !npc.isAffectedBySkill(TRAP_DISPLAY.getSkillId()) && (getRandom(100) < 50))
		{
			npc.doCast(TRAP_DISPLAY.getSkill());
		}
	}
	
	/**
	 * Handles logic when an {@code Npc} is attacked by a {@code Player}.<br>
	 * This method manages special behaviors for different NPC types like eggs and dinosaurs.<br>
	 * It triggers skill usage based on health percentages and proximity to the attacker.
	 * @param npc The {@code Npc} being attacked.
	 * @param attacker The {@code Player} performing the attack.
	 * @param damage The amount of damage dealt.
	 * @param isSummon Whether the attack was performed by a summon.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		final int npcId = npc.getId();
		if (npcId == EGG)
		{
			if ((getRandom(100) <= 80) && npc.isScriptValue(0))
			{
				npc.setScriptValue(1);
				final Playable playable = isSummon ? attacker.getSummon() : attacker;
				World.forEachVisibleObjectInRange(npc, Attackable.class, 500, monster ->
				{
					if ((getRandomBoolean()))
					{
						addAttackDesire(monster, playable);
					}
				});
			}
		}
		else if (ArrayUtil.contains(TREX, npcId))
		{
			// A displaying Tyrannosaurus uses no skills.
			if (npc.isAffectedBySkill(TRAP_DISPLAY.getSkillId()))
			{
				return;
			}
			
			final Playable playable = isSummon ? attacker.getSummon() : attacker;
			final int chance = getRandom(100);
			if ((chance < 2) && !playable.getEffectList().hasAbnormalType(BLOW_SILENCE.getSkill().getAbnormalType()))
			{
				if (!npc.isSkillDisabled(BLOW_SILENCE.getSkill()))
				{
					npc.setTarget(playable);
					npc.doCast(BLOW_SILENCE.getSkill());
				}
			}
			else if ((chance < 4) && !playable.getEffectList().hasAbnormalType(STUN_TRICK.getSkill().getAbnormalType()))
			{
				if (!npc.isSkillDisabled(STUN_TRICK.getSkill()))
				{
					npc.setTarget(playable);
					npc.doCast(STUN_TRICK.getSkill());
				}
			}
			else if (chance < 7)
			{
				if (!npc.isSkillDisabled(DD_TRICK.getSkill()))
				{
					npc.setTarget(playable);
					npc.doCast(DD_TRICK.getSkill());
				}
			}
			else if ((chance < 33) && !npc.getEffectList().hasAbnormalType(SELF_BUFF.getSkill().getAbnormalType()))
			{
				if (!npc.isSkillDisabled(SELF_BUFF.getSkill()))
				{
					npc.setTarget(npc);
					npc.doCast(SELF_BUFF.getSkill());
				}
			}
		}
		else
		{
			Creature target = null;
			final int probPhysicalSpecial1 = npc.getTemplate().getParameters().getInt("ProbPhysicalSpecial1", 0);
			final int probPhysicalSpecial2 = npc.getTemplate().getParameters().getInt("ProbPhysicalSpecial2", 0);
			final SkillHolder selfRangeBuff1 = npc.getTemplate().getParameters().getObject("SelfRangeBuff1", SkillHolder.class);
			final SkillHolder physicalSpecial1 = npc.getTemplate().getParameters().getObject("PhysicalSpecial1", SkillHolder.class);
			final SkillHolder physicalSpecial2 = npc.getTemplate().getParameters().getObject("PhysicalSpecial2", SkillHolder.class);
			
			final double hpPercent = ((npc.getCurrentHp() / npc.getMaxHp()) * 100);
			if (hpPercent <= 50)
			{
				npc.getVariables().set("SKILL_MULTIPLER", 2);
			}
			else
			{
				npc.getVariables().set("SKILL_MULTIPLER", 1);
			}
			
			if ((hpPercent <= 30) && (npc.getVariables().getInt("SELFBUFF_USED") == 0))
			{
				final Attackable mob = npc.asAttackable();
				target = mob.getMostHated();
				mob.clearAggroList();
				if (!npc.isSkillDisabled(selfRangeBuff1.getSkill()))
				{
					npc.getVariables().set("SELFBUFF_USED", 1);
					npc.doCast(selfRangeBuff1.getSkill());
					npc.setRunning();
					npc.getAI().setIntentionAttack(target);
				}
			}
			
			if (target != null)
			{
				final int skillMultiplier = npc.getVariables().getInt("SKILL_MULTIPLER");
				if ((getRandom(100) <= (probPhysicalSpecial1 * skillMultiplier)) && !npc.isSkillDisabled(physicalSpecial1.getSkill()))
				{
					npc.setTarget(target);
					npc.doCast(physicalSpecial1.getSkill());
				}
				
				if ((getRandom(100) <= (probPhysicalSpecial2 * skillMultiplier)) && !npc.isSkillDisabled(physicalSpecial2.getSkill()))
				{
					npc.setTarget(target);
					npc.doCast(physicalSpecial2.getSkill());
				}
			}
		}
	}
	
	/**
	 * This method is called when an {@code Npc} spawns.<br>
	 * It initializes specific quest timers and variables based on the NPC ID.<br>
	 * It handles special logic for Sprigant and T-Rex types.
	 * @param npc The {@code Npc} instance that was just spawned.
	 */
	@Override
	public void onSpawn(Npc npc)
	{
		final int npcId = npc.getId();
		if (ArrayUtil.contains(SPRIGNANT, npcId))
		{
			startScriptTimer("USE_SKILL", 15000, npc);
		}
		else if (ArrayUtil.contains(TREX, npcId))
		{
			final int collectGhost = npc.getTemplate().getParameters().getInt("CollectGhost", 0);
			final int collectDespawn = npc.getTemplate().getParameters().getInt("CollectGhostDespawnTime", 30);
			
			if (collectGhost == 1)
			{
				startScriptTimer("GHOST_DESPAWN", collectDespawn * 60000, npc);
			}
		}
		else
		{
			npc.getVariables().set("SELFBUFF_USED", 0);
			npc.getVariables().set("SKILL_MULTIPLER", 1);
		}
	}
	
	/**
	 * This is the main entry point for the {@code PrimevalIsle} class.<br>
	 * It initializes a new instance of the script.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new PrimevalIsle();
	}
}
