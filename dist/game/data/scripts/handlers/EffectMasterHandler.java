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
package handlers;

import java.util.logging.Logger;

import org.l2jmobius.gameserver.handler.EffectHandler;

import handlers.skill.effects.*;

/**
 * This class serves as the primary handler for managing game effects.<br>
 * It coordinates how various effects are processed and applied within the {@code handlers} package.
 * @author NosBit, Mobius
 */
public class EffectMasterHandler
{
	private static final Logger LOGGER = Logger.getLogger(EffectMasterHandler.class.getName());
	
	/**
	 * This method serves as the entry point for registering effect handlers.<br>
	 * It initializes various game effects by linking them to the {@code EffectHandler} instance.<br>
	 * Each handler is registered using its unique string identifier.
	 * @param args The command line arguments passed during startup.
	 */
	public static void main(String[] args)
	{
		EffectHandler.getInstance().registerHandler("Accuracy", Accuracy::new);
		EffectHandler.getInstance().registerHandler("AddHate", AddHate::new);
		EffectHandler.getInstance().registerHandler("ApplySkillEffects", ApplySkillEffects::new);
		EffectHandler.getInstance().registerHandler("AttackTrait", AttackTrait::new);
		EffectHandler.getInstance().registerHandler("Backstab", Backstab::new);
		EffectHandler.getInstance().registerHandler("Betray", Betray::new);
		EffectHandler.getInstance().registerHandler("BlockAbnormalSlot", BlockAbnormalSlot::new);
		EffectHandler.getInstance().registerHandler("BlockChat", BlockChat::new);
		EffectHandler.getInstance().registerHandler("BlockParty", BlockParty::new);
		EffectHandler.getInstance().registerHandler("BlockResurrection", BlockResurrection::new);
		EffectHandler.getInstance().registerHandler("Bluff", Bluff::new);
		EffectHandler.getInstance().registerHandler("Buff", Buff::new);
		EffectHandler.getInstance().registerHandler("CallParty", CallParty::new);
		EffectHandler.getInstance().registerHandler("CallPc", CallPc::new);
		EffectHandler.getInstance().registerHandler("CallSkill", CallSkill::new);
		EffectHandler.getInstance().registerHandler("ChainHeal", ChainHeal::new);
		EffectHandler.getInstance().registerHandler("ChameleonRest", ChameleonRest::new);
		EffectHandler.getInstance().registerHandler("ChangeFace", ChangeFace::new);
		EffectHandler.getInstance().registerHandler("ChangeFishingMastery", ChangeFishingMastery::new);
		EffectHandler.getInstance().registerHandler("ChangeHairColor", ChangeHairColor::new);
		EffectHandler.getInstance().registerHandler("ChangeHairStyle", ChangeHairStyle::new);
		EffectHandler.getInstance().registerHandler("ClanGate", ClanGate::new);
		EffectHandler.getInstance().registerHandler("Confuse", Confuse::new);
		EffectHandler.getInstance().registerHandler("ConsumeBody", ConsumeBody::new);
		EffectHandler.getInstance().registerHandler("CpDamPercent", CpDamPercent::new);
		EffectHandler.getInstance().registerHandler("CpHeal", CpHeal::new);
		EffectHandler.getInstance().registerHandler("CpHealOverTime", CpHealOverTime::new);
		EffectHandler.getInstance().registerHandler("CpHealPercent", CpHealPercent::new);
		EffectHandler.getInstance().registerHandler("CpRegen", CpRegen::new);
		EffectHandler.getInstance().registerHandler("CriticalDamage", CriticalDamage::new);
		EffectHandler.getInstance().registerHandler("CriticalDamagePosition", CriticalDamagePosition::new);
		EffectHandler.getInstance().registerHandler("CriticalRate", CriticalRate::new);
		EffectHandler.getInstance().registerHandler("CriticalRatePositionBonus", CriticalRatePositionBonus::new);
		EffectHandler.getInstance().registerHandler("CrystalGradeModify", CrystalGradeModify::new);
		EffectHandler.getInstance().registerHandler("CubicMastery", CubicMastery::new);
		EffectHandler.getInstance().registerHandler("DamOverTime", DamOverTime::new);
		EffectHandler.getInstance().registerHandler("DamOverTimePercent", DamOverTimePercent::new);
		EffectHandler.getInstance().registerHandler("DeathLink", DeathLink::new);
		EffectHandler.getInstance().registerHandler("Debuff", Debuff::new);
		EffectHandler.getInstance().registerHandler("DefenceAttribute", DefenceAttribute::new);
		EffectHandler.getInstance().registerHandler("DefenceTrait", DefenceTrait::new);
		EffectHandler.getInstance().registerHandler("DeleteHate", DeleteHate::new);
		EffectHandler.getInstance().registerHandler("DeleteHateOfMe", DeleteHateOfMe::new);
		EffectHandler.getInstance().registerHandler("DetectHiddenObjects", DetectHiddenObjects::new);
		EffectHandler.getInstance().registerHandler("Detection", Detection::new);
		EffectHandler.getInstance().registerHandler("Disarm", Disarm::new);
		EffectHandler.getInstance().registerHandler("DispelAll", DispelAll::new);
		EffectHandler.getInstance().registerHandler("DispelByCategory", DispelByCategory::new);
		EffectHandler.getInstance().registerHandler("DispelBySlot", DispelBySlot::new);
		EffectHandler.getInstance().registerHandler("DispelBySlotProbability", DispelBySlotProbability::new);
		EffectHandler.getInstance().registerHandler("Distrust", Distrust::new);
		EffectHandler.getInstance().registerHandler("EnableCloak", EnableCloak::new);
		EffectHandler.getInstance().registerHandler("EnergyDamage", EnergyDamage::new);
		EffectHandler.getInstance().registerHandler("EnlargeAbnormalSlot", EnlargeAbnormalSlot::new);
		EffectHandler.getInstance().registerHandler("ElementSeed", ElementSeed::new);
		EffectHandler.getInstance().registerHandler("Escape", Escape::new);
		EffectHandler.getInstance().registerHandler("FakeDeath", FakeDeath::new);
		EffectHandler.getInstance().registerHandler("FatalBlow", FatalBlow::new);
		EffectHandler.getInstance().registerHandler("Fear", Fear::new);
		EffectHandler.getInstance().registerHandler("Fishing", Fishing::new);
		EffectHandler.getInstance().registerHandler("Flag", Flag::new);
		EffectHandler.getInstance().registerHandler("FocusEnergy", FocusEnergy::new);
		EffectHandler.getInstance().registerHandler("FocusMaxEnergy", FocusMaxEnergy::new);
		EffectHandler.getInstance().registerHandler("GetAgro", GetAgro::new);
		EffectHandler.getInstance().registerHandler("GiveRecommendation", GiveRecommendation::new);
		EffectHandler.getInstance().registerHandler("GiveSp", GiveSp::new);
		EffectHandler.getInstance().registerHandler("Grow", Grow::new);
		EffectHandler.getInstance().registerHandler("Harvesting", Harvesting::new);
		EffectHandler.getInstance().registerHandler("HeadquarterCreate", HeadquarterCreate::new);
		EffectHandler.getInstance().registerHandler("Heal", Heal::new);
		EffectHandler.getInstance().registerHandler("HealOverTime", HealOverTime::new);
		EffectHandler.getInstance().registerHandler("HealPercent", HealPercent::new);
		EffectHandler.getInstance().registerHandler("Hide", Hide::new);
		EffectHandler.getInstance().registerHandler("HpByLevel", HpByLevel::new);
		EffectHandler.getInstance().registerHandler("HpDrain", HpDrain::new);
		EffectHandler.getInstance().registerHandler("HpRegen", HpRegen::new);
		EffectHandler.getInstance().registerHandler("ImmobileBuff", ImmobileBuff::new);
		EffectHandler.getInstance().registerHandler("ImmobilePetBuff", ImmobilePetBuff::new);
		EffectHandler.getInstance().registerHandler("Invincible", Invincible::new);
		EffectHandler.getInstance().registerHandler("Lethal", Lethal::new);
		EffectHandler.getInstance().registerHandler("Lucky", Lucky::new);
		EffectHandler.getInstance().registerHandler("MagicCriticalRate", MagicCriticalRate::new);
		EffectHandler.getInstance().registerHandler("MagicMpCost", MagicMpCost::new);
		EffectHandler.getInstance().registerHandler("MagicalAttack", MagicalAttack::new);
		EffectHandler.getInstance().registerHandler("MagicalAttackSpeed", MagicalAttackSpeed::new);
		EffectHandler.getInstance().registerHandler("MagicalDamage", MagicalDamage::new);
		EffectHandler.getInstance().registerHandler("MagicalDamageByAbnormal", MagicalDamageByAbnormal::new);
		EffectHandler.getInstance().registerHandler("MagicalDamageMp", MagicalDamageMp::new);
		EffectHandler.getInstance().registerHandler("MagicalDefence", MagicalDefence::new);
		EffectHandler.getInstance().registerHandler("ManaDamOverTime", ManaDamOverTime::new);
		EffectHandler.getInstance().registerHandler("ManaHeal", ManaHeal::new);
		EffectHandler.getInstance().registerHandler("ManaHealByLevel", ManaHealByLevel::new);
		EffectHandler.getInstance().registerHandler("ManaHealOverTime", ManaHealOverTime::new);
		EffectHandler.getInstance().registerHandler("ManaHealPercent", ManaHealPercent::new);
		EffectHandler.getInstance().registerHandler("MaxCp", MaxCp::new);
		EffectHandler.getInstance().registerHandler("MaxHp", MaxHp::new);
		EffectHandler.getInstance().registerHandler("MaxMp", MaxMp::new);
		EffectHandler.getInstance().registerHandler("MpByLevel", MpByLevel::new);
		EffectHandler.getInstance().registerHandler("MpConsumePerLevel", MpConsumePerLevel::new);
		EffectHandler.getInstance().registerHandler("MpRegen", MpRegen::new);
		EffectHandler.getInstance().registerHandler("Mute", Mute::new);
		EffectHandler.getInstance().registerHandler("NightStatModify", NightStatModify::new);
		EffectHandler.getInstance().registerHandler("NoblesseBless", NoblesseBless::new);
		EffectHandler.getInstance().registerHandler("OpenChest", OpenChest::new);
		EffectHandler.getInstance().registerHandler("OpenCommonRecipeBook", OpenCommonRecipeBook::new);
		EffectHandler.getInstance().registerHandler("OpenDoor", OpenDoor::new);
		EffectHandler.getInstance().registerHandler("OpenDwarfRecipeBook", OpenDwarfRecipeBook::new);
		EffectHandler.getInstance().registerHandler("Paralyze", Paralyze::new);
		EffectHandler.getInstance().registerHandler("Passive", Passive::new);
		EffectHandler.getInstance().registerHandler("Petrification", Petrification::new);
		EffectHandler.getInstance().registerHandler("PhysicalAttack", PhysicalAttack::new);
		EffectHandler.getInstance().registerHandler("PhysicalAttackSpeed", PhysicalAttackSpeed::new);
		EffectHandler.getInstance().registerHandler("PhysicalDamage", PhysicalDamage::new);
		EffectHandler.getInstance().registerHandler("PhysicalDamageHpLink", PhysicalDamageHpLink::new);
		EffectHandler.getInstance().registerHandler("PhysicalDamageMute", PhysicalDamageMute::new);
		EffectHandler.getInstance().registerHandler("PhysicalDefence", PhysicalDefence::new);
		EffectHandler.getInstance().registerHandler("PhysicalEvasion", PhysicalEvasion::new);
		EffectHandler.getInstance().registerHandler("PhysicalMute", PhysicalMute::new);
		EffectHandler.getInstance().registerHandler("PhysicalSkillPower", PhysicalSkillPower::new);
		EffectHandler.getInstance().registerHandler("PolearmSingleTarget", PolearmSingleTarget::new);
		EffectHandler.getInstance().registerHandler("ProtectionBlessing", ProtectionBlessing::new);
		EffectHandler.getInstance().registerHandler("Pumping", Pumping::new);
		EffectHandler.getInstance().registerHandler("RandomizeHate", RandomizeHate::new);
		EffectHandler.getInstance().registerHandler("RebalanceHP", RebalanceHP::new);
		EffectHandler.getInstance().registerHandler("Recovery", Recovery::new);
		EffectHandler.getInstance().registerHandler("Reeling", Reeling::new);
		EffectHandler.getInstance().registerHandler("Relax", Relax::new);
		EffectHandler.getInstance().registerHandler("ResistSkill", ResistSkill::new);
		EffectHandler.getInstance().registerHandler("Restoration", Restoration::new);
		EffectHandler.getInstance().registerHandler("RestorationRandom", RestorationRandom::new);
		EffectHandler.getInstance().registerHandler("Resurrection", Resurrection::new);
		EffectHandler.getInstance().registerHandler("ResurrectionSpecial", ResurrectionSpecial::new);
		EffectHandler.getInstance().registerHandler("Ride", Ride::new);
		EffectHandler.getInstance().registerHandler("Root", Root::new);
		EffectHandler.getInstance().registerHandler("RunAway", RunAway::new);
		EffectHandler.getInstance().registerHandler("ServitorShare", ServitorShare::new);
		EffectHandler.getInstance().registerHandler("SetSkill", SetSkill::new);
		EffectHandler.getInstance().registerHandler("SilentMove", SilentMove::new);
		EffectHandler.getInstance().registerHandler("SkillTurning", SkillTurning::new);
		EffectHandler.getInstance().registerHandler("Sleep", Sleep::new);
		EffectHandler.getInstance().registerHandler("Sow", Sow::new);
		EffectHandler.getInstance().registerHandler("Speed", Speed::new);
		EffectHandler.getInstance().registerHandler("Spoil", Spoil::new);
		EffectHandler.getInstance().registerHandler("StatByMoveType", StatByMoveType::new);
		EffectHandler.getInstance().registerHandler("StatUp", StatUp::new);
		EffectHandler.getInstance().registerHandler("StatModify", StatModify::new);
		EffectHandler.getInstance().registerHandler("StaticDamage", StaticDamage::new);
		EffectHandler.getInstance().registerHandler("StealAbnormal", StealAbnormal::new);
		EffectHandler.getInstance().registerHandler("Stun", Stun::new);
		EffectHandler.getInstance().registerHandler("Summon", Summon::new);
		EffectHandler.getInstance().registerHandler("SummonAgathion", SummonAgathion::new);
		EffectHandler.getInstance().registerHandler("SummonCubic", SummonCubic::new);
		EffectHandler.getInstance().registerHandler("SummonNpc", SummonNpc::new);
		EffectHandler.getInstance().registerHandler("SummonPet", SummonPet::new);
		EffectHandler.getInstance().registerHandler("SummonTrap", SummonTrap::new);
		EffectHandler.getInstance().registerHandler("Sweeper", Sweeper::new);
		EffectHandler.getInstance().registerHandler("TakeCastle", TakeCastle::new);
		EffectHandler.getInstance().registerHandler("TargetCancel", TargetCancel::new);
		EffectHandler.getInstance().registerHandler("TargetMe", TargetMe::new);
		EffectHandler.getInstance().registerHandler("TargetMeProbability", TargetMeProbability::new);
		EffectHandler.getInstance().registerHandler("Teleport", Teleport::new);
		EffectHandler.getInstance().registerHandler("TeleportToTarget", TeleportToTarget::new);
		EffectHandler.getInstance().registerHandler("TransferDamage", TransferDamage::new);
		EffectHandler.getInstance().registerHandler("TransferHate", TransferHate::new);
		EffectHandler.getInstance().registerHandler("TrapDetect", TrapDetect::new);
		EffectHandler.getInstance().registerHandler("TrapRemove", TrapRemove::new);
		EffectHandler.getInstance().registerHandler("TriggerSkillByAvoid", TriggerSkillByAvoid::new);
		EffectHandler.getInstance().registerHandler("TriggerSkillByDamageDealt", TriggerSkillByDamageDealt::new);
		EffectHandler.getInstance().registerHandler("TriggerSkillByDamageReceived", TriggerSkillByDamageReceived::new);
		EffectHandler.getInstance().registerHandler("TriggerSkillBySkill", TriggerSkillBySkill::new);
		EffectHandler.getInstance().registerHandler("TwoHandedBluntBonus", TwoHandedBluntBonus::new);
		EffectHandler.getInstance().registerHandler("TwoHandedSwordBonus", TwoHandedSwordBonus::new);
		EffectHandler.getInstance().registerHandler("Unsummon", Unsummon::new);
		EffectHandler.getInstance().registerHandler("UnsummonAgathion", UnsummonAgathion::new);
		EffectHandler.getInstance().registerHandler("VitalityPointUp", VitalityPointUp::new);
		LOGGER.info(EffectMasterHandler.class.getSimpleName() + ": Loaded " + EffectHandler.getInstance().size() + " effect handlers.");
	}
}
