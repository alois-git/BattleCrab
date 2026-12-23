# CT_0 AI / NPC script inventory

Every Java script under CT_0 `dist/game/data/scripts/{ai,conquerablehalls,custom,events}`
and where BattleCrab stands on it (2026-12-20). The user's rule: port each
fresh from CT_0 and delete the Classic port, as was done for the quests.

Status:
- **ct0**: ported from CT_0.
- **classic**: BattleCrab has a port of the *Classic* script (or an
  engine-side equivalent); re-port from CT_0 and delete the Classic code.
- **missing**: nothing in BattleCrab yet.
- **custom**: CT_0 custom/event content, off by default; lowest priority.

Counts: classic 0, ct0 130, custom 22, missing 0.

BattleCrab scripts with **no CT_0 counterpart** (Classic-only, their html is
not in the CT_0 dist, so their NPCs are silent): `cave_maiden.rs`
(DragonValley), `den_of_evil.rs`, `pytan.rs` (LairOfAntharas),
`clan_hall_auctioneer.rs`, `clan_hall_door_manager.rs`,
`clan_hall_manager.rs` (CT_0 does these in core instance classes),
`oly_buffer.rs`, `baby_pets.rs` (core in CT_0). (`mammons.rs` is gone:
the Mammons now come from CT_0's `random_spawn`, see HANDOFF.) Delete each when its CT_0 replacement lands.

| CT_0 script | Lines | Status | BattleCrab |
|---|---|---|---|
| `ai/areas/BeastFarm/FeedableBeasts.java` | 622 | ct0 | `scripts/feedable_beasts.rs`, `game_loop/servitor/tamed_beast.rs` |
| `ai/areas/BeastFarm/PastureRaiders.java` | 92 | ct0 | `scripts/area_ais.rs` |
| `ai/areas/BeastFarm/Tunatun/Tunatun.java` | 110 | ct0 | `scripts/tunatun.rs`, `scripts/q00020_bring_up_with_love.rs` |
| `ai/areas/CrumaTower/CrumaTower.java` | 105 | ct0 | `scripts/cruma_tower.rs` |
| `ai/areas/CrumaTower/SummonPc.java` | 123 | ct0 | `scripts/area_ais.rs` |
| `ai/areas/DwarvenVillage/Toma/Toma.java` | 133 | ct0 | `scripts/toma.rs`, `game_loop/npc/area.rs` |
| `ai/areas/ForestOfTheDead/CorpseOfDeadman.java` | 67 | ct0 | `scripts/area_spawn_ais.rs` |
| `ai/areas/ForestOfTheDead/EilhalderVonHellmann.java` | 118 | ct0 | `game_loop/npc/area.rs` |
| `ai/areas/ForgeOfTheGods/Rooney.java` | 165 | ct0 | `scripts/rooney.rs` |
| `ai/areas/FrozenLabyrinth/FrozenLabyrinth.java` | 86 | ct0 | `scripts/frozen_labyrinth.rs` |
| `ai/areas/FrozenLabyrinth/IceQueensCastle/IceQueensCastle.java` | 425 | ct0 | `scripts/ice_queens_castle.rs` |
| `ai/areas/FrozenLabyrinth/Rafforty/Rafforty.java` | 118 | ct0 | `scripts/rafforty.rs` |
| `ai/areas/HotSprings/HotSprings.java` | 170 | ct0 | `scripts/hot_springs.rs` |
| `ai/areas/ImperialTomb/FourSepulchers/FourSepulchers.java` | 952 | ct0 | `scripts/four_sepulchers.rs` |
| `ai/areas/ImperialTomb/ImperialTombRooms.java` | 346 | ct0 | `scripts/imperial_tomb_rooms.rs` |
| `ai/areas/KetraOrcOutpust/KetraOrcSupport/KetraOrcSupport.java` | 278 | ct0 | `scripts/tribe_support.rs` |
| `ai/areas/MonasteryOfSilence/MonasteryOfSilence.java` | 262 | ct0 | `scripts/monastery_of_silence.rs` |
| `ai/areas/PaganTemple/AltarGatekeeper.java` | 77 | ct0 | `scripts/area_spawn_ais.rs` |
| `ai/areas/PaganTemple/AndreasVanHalter.java` | 489 | ct0 | `scripts/andreas_van_halter.rs` |
| `ai/areas/PaganTemple/GatekeeperZombie.java` | 109 | ct0 | `scripts/area_ais.rs` |
| `ai/areas/PaganTemple/PaganKeys.java` | 129 | ct0 | `scripts/pagan_keys.rs` |
| `ai/areas/PaganTemple/PaganTeleporters/PaganTeleporters.java` | 178 | ct0 | `scripts/pagan_teleporters.rs` |
| `ai/areas/PlainsOfDion/PlainsOfDion.java` | 139 | ct0 | `scripts/plains_of_dion.rs` |
| `ai/areas/PrimevalIsle/ElrokiTeleporters/ElrokiTeleporters.java` | 103 | ct0 | `scripts/elroki_teleporters.rs` |
| `ai/areas/PrimevalIsle/PrimevalIsle.java` | 412 | ct0 | `scripts/primeval_isle.rs` |
| `ai/areas/PrimevalIsle/Vervato/Vervato.java` | 201 | ct0 | `scripts/vervato.rs` |
| `ai/areas/Rune/RuneCastle/Venom/Venom.java` | 520 | ct0 | `scripts/venom.rs` |
| `ai/areas/Rune/ValleyOfSaints/SplendorNinjas.java` | 138 | ct0 | `scripts/area_ais.rs` |
| `ai/areas/TowerOfInsolence/ToIVortex/ToIVortex.java` | 162 | ct0 | `scripts/misc_npcs.rs` |
| `ai/areas/VarkaSilenosBarracks/VarkaSilenosSupport/VarkaSilenosSupport.java` | 279 | ct0 | `scripts/tribe_support.rs` |
| `ai/bosses/Antharas/Antharas.java` | 1192 | ct0 | `scripts/antharas.rs`, `game_loop/npc/bosses/grand_boss.rs` |
| `ai/bosses/Baium/Baium.java` | 1060 | ct0 | `scripts/baium.rs`, `game_loop/npc/bosses/grand_boss.rs` |
| `ai/bosses/Core/Core.java` | 395 | ct0 | `scripts/core_boss.rs`, `game_loop/npc/bosses/grand_boss.rs` |
| `ai/bosses/DrChaos/DrChaos.java` | 447 | ct0 | `scripts/dr_chaos.rs` |
| `ai/bosses/Frintezza/Frintezza.java` | 1784 | ct0 | `scripts/frintezza.rs`, `game_loop/npc/bosses/grand_boss.rs` |
| `ai/bosses/Orfen/Orfen.java` | 505 | ct0 | `scripts/orfen.rs`, `game_loop/npc/bosses/grand_boss.rs` |
| `ai/bosses/QueenAnt/QueenAnt.java` | 572 | ct0 | `scripts/queen_ant.rs`, `game_loop/npc/bosses/grand_boss.rs` |
| `ai/bosses/Sailren/Sailren.java` | 612 | ct0 | `scripts/sailren.rs` |
| `ai/bosses/Valakas/Valakas.java` | 1067 | ct0 | `scripts/valakas.rs`, `game_loop/npc/bosses/grand_boss.rs` |
| `ai/bosses/Zaken/Zaken.java` | 1368 | ct0 | `scripts/zaken.rs`, `game_loop/npc/bosses/grand_boss.rs` |
| `ai/others/Abercrombie/Abercrombie.java` | 83 | ct0 | `scripts/abercrombie.rs` |
| `ai/others/ArenaManager/ArenaManager.java` | 126 | ct0 | `scripts/misc_npcs.rs` |
| `ai/others/Asamah/Asamah.java` | 91 | ct0 | `scripts/asamah.rs` |
| `ai/others/AttackLowLevelMonsters.java` | 104 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/BerserkerMonsters/BerserkerMonsters.java` | 141 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/BlackJudge/BlackJudge.java` | 130 | ct0 | `scripts/black_judge.rs` |
| `ai/others/CastleBlacksmith/CastleBlacksmith.java` | 106 | ct0 | `scripts/castle_services.rs` |
| `ai/others/CastleChamberlain/CastleChamberlain.java` | 1545 | ct0 | `scripts/castle_chamberlain.rs`, `game_loop/manor/mod.rs` |
| `ai/others/CastleCourtMagician/CastleCourtMagician.java` | 338 | ct0 | `scripts/castle_court_magician.rs` |
| `ai/others/CastleMercenaryManager/CastleMercenaryManager.java` | 195 | ct0 | `scripts/castle_services.rs` |
| `ai/others/CastleSiegeManager/CastleSiegeManager.java` | 124 | ct0 | `scripts/castle_services.rs` |
| `ai/others/CastleTeleporter/CastleTeleporter.java` | 138 | ct0 | `scripts/castle_services.rs` |
| `ai/others/CastleWarehouse/CastleWarehouse.java` | 154 | ct0 | `scripts/castle_services.rs` |
| `ai/others/Chests.java` | 161 | ct0 | `scripts/chests.rs` |
| `ai/others/ClanTrader/ClanTrader.java` | 165 | ct0 | `scripts/clan_trader.rs` |
| `ai/others/ClassMaster/ClassMaster.java` | 1231 | ct0 | `scripts/class_master.rs`, `data/class_master_data.rs` |
| `ai/others/CoupleMonsters.java` | 134 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/DaggerBackAttack.java` | 100 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/Dorian/Dorian.java` | 89 | ct0 | `scripts/dorian.rs` |
| `ai/others/FairyTrees.java` | 110 | ct0 | `scripts/mob_behaviours.rs` |
| `ai/others/FleeMonsters.java` | 102 | ct0 | `scripts/mob_behaviours.rs` |
| `ai/others/GatekeeperSpirit/GatekeeperSpirit.java` | 181 | ct0 | `scripts/gatekeeper_spirit.rs` |
| `ai/others/Gordon.java` | 78 | ct0 | `scripts/area_ais.rs` (route in `game_loop/npc/walkers.rs`) |
| `ai/others/HealerTrainer/HealerTrainer.java` | 157 | ct0 | `scripts/healer_trainer.rs` |
| `ai/others/HelpHero.java` | 89 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/HuntingGroundsTeleport/HuntingGroundsTeleport.java` | 164 | ct0 | `scripts/hunting_grounds_teleport.rs` |
| `ai/others/Kier/Kier.java` | 80 | ct0 | `scripts/kier.rs` |
| `ai/others/ManorManager/ManorManager.java` | 211 | ct0 | `scripts/manor_manager.rs`, `game_loop/manor/mod.rs` |
| `ai/others/MonumentOfHeroes/MonumentOfHeroes.java` | 162 | ct0 | `scripts/monument_of_heroes.rs` |
| `ai/others/NewbieHelper/NewbieHelper.java` | 141 | ct0 | `scripts/newbie_helper.rs` |
| `ai/others/NewbieTravelToken/NewbieTravelToken.java` | 127 | ct0 | `scripts/newbie_travel_token.rs` |
| `ai/others/NonLethalableNpcs.java` | 70 | ct0 | `game_loop/skills/instant.rs`, `scripts/mob_behaviours.rs` |
| `ai/others/NpcBuffers/impl/CabaleBuffer.java` | 330 | ct0 | `scripts/cabale_buffer.rs` |
| `ai/others/NpcBuffers/NpcBufferAI.java` | 242 | ct0 | `scripts/npc_buffers.rs`, `game_loop/quests/ctx_relations.rs` |
| `ai/others/NpcBuffers/NpcBufferData.java` | 71 | ct0 | `scripts/npc_buffers.rs`, `game_loop/quests/ctx_relations.rs` |
| `ai/others/NpcBuffers/NpcBuffers.java` | 98 | ct0 | `scripts/npc_buffers.rs`, `game_loop/quests/ctx_relations.rs` |
| `ai/others/NpcBuffers/NpcBuffersData.java` | 144 | ct0 | `scripts/npc_buffers.rs`, `game_loop/quests/ctx_relations.rs` |
| `ai/others/NpcBuffers/NpcBufferSkillData.java` | 101 | ct0 | `scripts/npc_buffers.rs`, `game_loop/quests/ctx_relations.rs` |
| `ai/others/OracleTeleport/OracleTeleport.java` | 437 | ct0 | `scripts/oracle_teleport.rs` |
| `ai/others/PolymorphingAngel.java` | 81 | ct0 | `scripts/mob_behaviours.rs` |
| `ai/others/PolymorphingOnAttack.java` | 159 | ct0 | `scripts/mob_behaviours.rs` |
| `ai/others/SeeThroughSilentMove.java` | 71 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/SelfExplosionMonsters.java` | 95 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/Selina/Selina.java` | 170 | ct0 | `scripts/selina.rs` |
| `ai/others/Servitors/Servitors.java` | 147 | ct0 | `scripts/servitors.rs` |
| `ai/others/Servitors/SinEater.java` | 215 | ct0 | `scripts/sin_eater.rs` |
| `ai/others/SevenSignsDungeonGuard.java` | 227 | ct0 | `scripts/seven_signs_dungeon_guard.rs` |
| `ai/others/SiegeGuards.java` | 287 | ct0 | `scripts/siege_guards.rs` |
| `ai/others/Spawns/DayNightSpawns.java` | 135 | ct0 | `game_loop/npc/spawn_scripts.rs` |
| `ai/others/Spawns/NoRandomActivity.java` | 80 | ct0 | `game_loop/npc/spawn_scripts.rs` |
| `ai/others/SpecialSkillMonsters.java` | 75 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/SummonPrivatesOnDeath.java` | 79 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/SymbolMaker/SymbolMaker.java` | 118 | ct0 | `scripts/misc_npcs.rs` |
| `ai/others/TeleportToRaceTrack/TeleportToRaceTrack.java` | 127 | ct0 | `game_loop/quests/ctx_player.rs`, `scripts/teleport_to_race_track.rs` |
| `ai/others/TeleportWithCharm/TeleportWithCharm.java` | 105 | ct0 | `scripts/teleport_with_charm.rs` |
| `ai/others/TimakOrcTroopLeader.java` | 99 | ct0 | `scripts/mob_behaviours.rs` |
| `ai/others/TownPets/TownPets.java` | 129 | ct0 | `scripts/town_pets.rs` |
| `ai/others/TurekOrcs.java` | 218 | ct0 | `scripts/turek_orcs.rs`, `game_loop/quests/ctx_npc_ai.rs` |
| `ai/others/ValakasTeleporters/ValakasTeleporters.java` | 240 | ct0 | `scripts/valakas_teleporters.rs` |
| `ai/others/VarkaKetra.java` | 267 | ct0 | `scripts/varka_ketra.rs` |
| `ai/others/VillageMaster/AllianceMaster/AllianceMaster.java` | 130 | ct0 | `scripts/alliance_master.rs`, `game_loop/clans/alliance.rs` |
| `ai/others/VillageMaster/ClanMaster/ClanMaster.java` | 664 | ct0 | `scripts/clan_master.rs`, `game_loop/clans/` |
| `ai/others/VillageMaster/DarkElfChange1/DarkElfChange1.java` | 185 | ct0 | `scripts/village_master.rs` |
| `ai/others/VillageMaster/DarkElfChange2/DarkElfChange2.java` | 224 | ct0 | `scripts/village_master.rs` |
| `ai/others/VillageMaster/DwarfBlacksmithChange1/DwarfBlacksmithChange1.java` | 195 | ct0 | `scripts/village_master.rs` |
| `ai/others/VillageMaster/DwarfBlacksmithChange2/DwarfBlacksmithChange2.java` | 192 | ct0 | `scripts/village_master.rs` |
| `ai/others/VillageMaster/DwarfWarehouseChange1/DwarfWarehouseChange1.java` | 195 | ct0 | `scripts/village_master.rs` |
| `ai/others/VillageMaster/DwarfWarehouseChange2/DwarfWarehouseChange2.java` | 192 | ct0 | `scripts/village_master.rs` |
| `ai/others/VillageMaster/ElfHumanClericChange2/ElfHumanClericChange2.java` | 274 | ct0 | `scripts/village_master.rs` |
| `ai/others/VillageMaster/ElfHumanFighterChange1/ElfHumanFighterChange1.java` | 386 | ct0 | `scripts/village_master.rs` |
| `ai/others/VillageMaster/ElfHumanFighterChange2/ElfHumanFighterChange2.java` | 547 | ct0 | `scripts/village_master.rs` |
| `ai/others/VillageMaster/ElfHumanWizardChange1/ElfHumanWizardChange1.java` | 356 | ct0 | `scripts/village_master.rs` |
| `ai/others/VillageMaster/ElfHumanWizardChange2/ElfHumanWizardChange2.java` | 347 | ct0 | `scripts/village_master.rs` |
| `ai/others/VillageMaster/FirstClassTransferTalk/FirstClassTransferTalk.java` | 194 | ct0 | `scripts/village_master.rs` |
| `ai/others/VillageMaster/GuildMaster/GuildMaster.java` | 785 | ct0 |  |
| `ai/others/VillageMaster/OrcChange1/OrcChange1.java` | 279 | ct0 | `scripts/village_master.rs` |
| `ai/others/VillageMaster/OrcChange2/OrcChange2.java` | 318 | ct0 | `scripts/village_master.rs` |
| `ai/others/WarriorFishingBlock.java` | 173 | ct0 | `scripts/warrior_fishing_block.rs` (the monsters a won fishing fight pulls out) |
| `ai/others/WarriorShouts.java` | 149 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/WyvernManager/WyvernManager.java` | 408 | ct0 | `scripts/wyvern_manager.rs` |
| `conquerablehalls/BanditStronghold/BanditStronghold.java` | 1285 | ct0 | `scripts/conquerable_halls.rs`, `game_loop/hall_siege/flag_war.rs` |
| `conquerablehalls/DevastatedCastle/DevastatedCastle.java` | 186 | ct0 | `scripts/conquerable_halls.rs`, `game_loop/hall_siege/` |
| `conquerablehalls/FortressOfResistance/FortressOfResistance.java` | 234 | ct0 | `scripts/conquerable_halls.rs`, `game_loop/hall_siege/` |
| `conquerablehalls/FortressOfTheDead/FortressOfTheDead.java` | 238 | ct0 | `scripts/conquerable_halls.rs`, `game_loop/hall_siege/` |
| `conquerablehalls/RainbowSpringsChateau/RainbowSpringsChateau.java` | 1514 | ct0 | `scripts/rainbow_springs_chateau.rs`, `game_loop/hall_siege/rainbow_springs.rs` |
| `conquerablehalls/WildBeastReserve/WildBeastReserve.java` | 1284 | ct0 | `scripts/conquerable_halls.rs`, `game_loop/hall_siege/flag_war.rs` |
| `custom/BankingAutoConvert.java` | 97 | custom |  |
| `custom/DelevelManager/DelevelManager.java` | 112 | custom |  |
| `custom/EchoCrystals/EchoCrystals.java` | 169 | custom |  |
| `custom/events/CaptureTheFlag/CtF.java` | 1948 | custom |  |
| `custom/events/Deathmatch/Deathmatch.java` | 1049 | custom |  |
| `custom/events/Elpies/Elpies.java` | 366 | custom | `scripts/mob_behaviours.rs` |
| `custom/events/Race/Race.java` | 564 | ct0 | `scripts/race.rs`, `game_loop/events/mod.rs` |
| `custom/events/TeamVsTeam/TvT.java` | 1416 | custom | removed: not retail (user, 2026-12-22) |
| `custom/events/Wedding/Wedding.java` | 254 | custom | `scripts/q00431_wedding_march.rs` |
| `custom/FactionSystem/FactionSystem.java` | 240 | custom |  |
| `custom/FakePlayers/GludioFakePlayers.java` | 162 | custom |  |
| `custom/FakePlayers/PvpFlaggingStopTask.java` | 108 | custom |  |
| `custom/FakePlayers/RandomEquipmentGenerator.java` | 641 | custom |  |
| `custom/FakePlayers/RandomFakePlayerGenerator.java` | 499 | custom |  |
| `custom/FakePlayers/RandomNameGenerator.java` | 139 | custom |  |
| `custom/MissQueen/MissQueen.java` | 161 | custom |  |
| `custom/NoblessMaster/NoblessMaster.java` | 128 | ct0 | `config/mod.rs`, `config/custom_pvp.rs` |
| `custom/NpcLocationInfo/NpcLocationInfo.java` | 297 | ct0 | `scripts/npc_location_info.rs` |
| `custom/RaidbossInfo/RaidbossInfo.java` | 126 | custom |  |
| `custom/SellBuff/SellBuffBypassHandler.java` | 604 | custom |  |
| `custom/SellBuff/SellBuffCommandHandler.java` | 96 | custom |  |
| `custom/ShadowWeapons/ShadowWeapons.java` | 103 | ct0 | `scripts/shadow_weapons.rs` |
| `custom/Transmog/Transmog.java` | 479 | custom |  |
| `events/Christmas/Christmas.java` | 167 | custom |  |
| `events/HeavyMedal/HeavyMedal.java` | 179 | custom |  |
| `events/L2Day/L2Day.java` | 245 | custom |  |
