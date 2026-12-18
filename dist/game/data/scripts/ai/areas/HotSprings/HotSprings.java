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
package ai.areas.HotSprings;

import java.util.List;

import org.l2jmobius.gameserver.data.xml.SkillData;
import org.l2jmobius.gameserver.entity.WorldObject;
import org.l2jmobius.gameserver.entity.actor.Creature;
import org.l2jmobius.gameserver.entity.actor.Npc;
import org.l2jmobius.gameserver.entity.actor.Player;
import org.l2jmobius.gameserver.mechanics.script.Script;
import org.l2jmobius.gameserver.mechanics.skill.BuffInfo;
import org.l2jmobius.gameserver.mechanics.skill.Skill;
import org.l2jmobius.gameserver.mechanics.skill.SkillCaster;

/**
 * This class handles the artificial intelligence for NPCs located in hot spring areas.<br>
 * It defines the behaviors and interactions specific to these locations.
 * @author Mobius
 */
public class HotSprings extends Script
{
	// NPCs
	private static final int BANDERSNATCHLING = 21314;
	private static final int FLAVA = 21316;
	private static final int ATROXSPAWN = 21317;
	private static final int NEPENTHES = 21319;
	private static final int ATROX = 21321;
	private static final int BANDERSNATCH = 21322;
	
	// Skills
	private static final int RHEUMATISM = 4551;
	private static final int CHOLERA = 4552;
	private static final int FLU = 4553;
	private static final int MALARIA = 4554;
	
	// Misc
	private static final int DISEASE_CHANCE = 10;
	
	/**
	 * Private constructor for the {@code HotSprings} class.<br>
	 * This constructor initializes the attack and skill see IDs for specific NPCs.<br>
	 * It prevents other classes from creating new instances of this script.
	 */
	private HotSprings()
	{
		addAttackId(BANDERSNATCHLING, FLAVA, ATROXSPAWN, NEPENTHES, ATROX, BANDERSNATCH);
		addSkillSeeId(BANDERSNATCHLING, FLAVA, ATROXSPAWN, NEPENTHES, ATROX, BANDERSNATCH);
	}
	
	/**
	 * Handles the logic when an {@code Npc} attacks a {@code Player}.<br>
	 * This method checks for random disease infections based on the NPC type.
	 * @param npc The {@code Npc} performing the attack.
	 * @param attacker The {@code Player} receiving the attack.
	 * @param damage The amount of damage dealt to the player.
	 * @param isSummon Indicates if the attack was performed by a summon.
	 */
	@Override
	public void onAttack(Npc npc, Player attacker, int damage, boolean isSummon)
	{
		spreadDisease(npc, attacker);
	}
	
	/**
	 * Handles the logic when a {@code Skill} is used near an {@code Npc}.<br>
	 * This method checks for random disease infections when the NPC is among the skill targets.
	 * @param npc The {@code Npc} that witnessed the skill.
	 * @param caster The {@code Player} who cast the skill.
	 * @param skill The {@code Skill} object used for the action.
	 * @param targets A {@code List} of {@code WorldObject} entities affected by the skill.
	 * @param isSummon A {@code boolean} indicating if the skill was used by a summon.
	 */
	@Override
	public void onSkillSee(Npc npc, Player caster, Skill skill, List<WorldObject> targets, boolean isSummon)
	{
		if (targets.contains(npc))
		{
			spreadDisease(npc, caster);
		}
	}
	
	/**
	 * Rolls the disease infections for a creature.<br>
	 * Malaria is rolled for every NPC, while the second disease depends on the NPC type.
	 * @param npc The {@code Npc} spreading the disease.
	 * @param creature The {@code Creature} that might be infected.
	 */
	private void spreadDisease(Npc npc, Creature creature)
	{
		if (getRandom(100) < DISEASE_CHANCE)
		{
			tryToInfect(npc, creature, MALARIA);
		}
		
		if (getRandom(100) < DISEASE_CHANCE)
		{
			switch (npc.getId())
			{
				case BANDERSNATCHLING:
				case ATROX:
				{
					tryToInfect(npc, creature, RHEUMATISM);
					break;
				}
				case FLAVA:
				case NEPENTHES:
				{
					tryToInfect(npc, creature, CHOLERA);
					break;
				}
				case ATROXSPAWN:
				case BANDERSNATCH:
				{
					tryToInfect(npc, creature, FLU);
					break;
				}
			}
		}
	}
	
	/**
	 * Attempts to apply a disease effect to a target creature.<br>
	 * It checks if the {@code Npc} can cast the skill associated with the {@code diseaseId}.<br>
	 * If successful, the {@code Npc} targets the {@code Creature} and casts the skill.
	 * @param npc The NPC attempting to spread the disease.
	 * @param creature The target creature that might be infected.
	 * @param diseaseId The unique identifier for the disease skill.
	 */
	private void tryToInfect(Npc npc, Creature creature, int diseaseId)
	{
		final BuffInfo info = creature.getEffectList().getBuffInfoBySkillId(diseaseId);
		final int skillLevel = (info == null) ? 1 : (info.getSkill().getLevel() < 10) ? info.getSkill().getLevel() + 1 : 10;
		final Skill skill = SkillData.getInstance().getSkill(diseaseId, skillLevel);
		if ((skill != null) && SkillCaster.checkUseConditions(npc, skill))
		{
			npc.setTarget(creature);
			npc.doCast(skill);
		}
	}
	
	/**
	 * This is the entry point for the {@code HotSprings} class.<br>
	 * It initializes a new instance of the script.
	 * @param args Command line arguments passed to the application.
	 */
	public static void main(String[] args)
	{
		new HotSprings();
	}
}
