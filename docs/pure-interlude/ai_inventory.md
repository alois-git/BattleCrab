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

Counts: classic 63, ct0 38, custom 21, missing 30.

BattleCrab scripts with **no CT_0 counterpart** (Classic-only, their html is
not in the CT_0 dist, so their NPCs are silent; HuntingGroundsTeleport,
GatekeeperSpirit and the Seven Signs NPCs wait for the Seven Signs system): `cave_maiden.rs`
(DragonValley), `den_of_evil.rs`, `pytan.rs` (LairOfAntharas),
`clan_hall_auctioneer.rs`, `clan_hall_door_manager.rs`,
`clan_hall_manager.rs` (CT_0 does these in core instance classes),
`mammons.rs`, `oly_buffer.rs`, `oly_manager.rs` (core instance class in
CT_0), `baby_pets.rs` (core in CT_0), the CastleDoorManager part of
`castle_services.rs`. Delete each when its CT_0 replacement lands.

| CT_0 script | Lines | Status | BattleCrab |
|---|---|---|---|
| `ai/areas/BeastFarm/FeedableBeasts.java` | 622 | classic | `game_loop/servitor/tamed_beast.rs`, `scripts/feedable_beasts.rs` |
| `ai/areas/BeastFarm/PastureRaiders.java` | 92 | ct0 | `scripts/area_ais.rs` |
| `ai/areas/BeastFarm/Tunatun/Tunatun.java` | 110 | classic | `scripts/tunatun.rs`, `scripts/q00020_bring_up_with_love.rs` |
| `ai/areas/CrumaTower/CrumaTower.java` | 105 | ct0 | `scripts/cruma_tower.rs` |
| `ai/areas/CrumaTower/SummonPc.java` | 123 | ct0 | `scripts/area_ais.rs` |
| `ai/areas/DwarvenVillage/Toma/Toma.java` | 133 | classic | `scheduler.rs`, `game_loop/boot.rs` |
| `ai/areas/ForestOfTheDead/CorpseOfDeadman.java` | 67 | ct0 | `scripts/area_spawn_ais.rs` |
| `ai/areas/ForestOfTheDead/EilhalderVonHellmann.java` | 118 | ct0 | `game_loop/npc/area.rs` |
| `ai/areas/ForgeOfTheGods/Rooney.java` | 165 | missing | `scripts/q00617_gather_the_flames.rs` |
| `ai/areas/FrozenLabyrinth/FrozenLabyrinth.java` | 86 | classic | `scripts/frozen_labyrinth.rs` |
| `ai/areas/FrozenLabyrinth/IceQueensCastle/IceQueensCastle.java` | 425 | missing |  |
| `ai/areas/FrozenLabyrinth/Rafforty/Rafforty.java` | 118 | missing | `scripts/q00648_an_ice_merchants_dream.rs` |
| `ai/areas/HotSprings/HotSprings.java` | 170 | classic | `scripts/hot_springs.rs` |
| `ai/areas/ImperialTomb/FourSepulchers/FourSepulchers.java` | 952 | classic | `world.rs`, `game_loop/upkeep/global_vars.rs` |
| `ai/areas/ImperialTomb/ImperialTombRooms.java` | 346 | missing |  |
| `ai/areas/KetraOrcOutpust/KetraOrcSupport/KetraOrcSupport.java` | 278 | classic | `scripts/tribe_support.rs` |
| `ai/areas/MonasteryOfSilence/MonasteryOfSilence.java` | 262 | missing |  |
| `ai/areas/PaganTemple/AltarGatekeeper.java` | 77 | ct0 | `scripts/area_spawn_ais.rs` |
| `ai/areas/PaganTemple/AndreasVanHalter.java` | 489 | missing |  |
| `ai/areas/PaganTemple/GatekeeperZombie.java` | 109 | ct0 | `scripts/area_ais.rs` |
| `ai/areas/PaganTemple/PaganKeys.java` | 129 | classic | `scripts/pagan_keys.rs` |
| `ai/areas/PaganTemple/PaganTeleporters/PaganTeleporters.java` | 178 | classic | `scripts/pagan_teleporters.rs` |
| `ai/areas/PlainsOfDion/PlainsOfDion.java` | 139 | classic | `scripts/plains_of_dion.rs` |
| `ai/areas/PrimevalIsle/ElrokiTeleporters/ElrokiTeleporters.java` | 103 | classic | `scripts/elroki_teleporters.rs` |
| `ai/areas/PrimevalIsle/PrimevalIsle.java` | 412 | classic | `scripts/primeval_isle.rs`, `scripts/elroki_teleporters.rs` |
| `ai/areas/PrimevalIsle/Vervato/Vervato.java` | 201 | missing |  |
| `ai/areas/Rune/RuneCastle/Venom/Venom.java` | 520 | missing | `scripts/q00324_sweetest_venom.rs`, `scripts/q00335_the_song_of_the_hunter.rs` |
| `ai/areas/Rune/ValleyOfSaints/SplendorNinjas.java` | 138 | ct0 | `scripts/area_ais.rs` |
| `ai/areas/TowerOfInsolence/ToIVortex/ToIVortex.java` | 162 | classic | `scripts/misc_npcs.rs` |
| `ai/areas/VarkaSilenosBarracks/VarkaSilenosSupport/VarkaSilenosSupport.java` | 279 | classic | `scripts/tribe_support.rs` |
| `ai/bosses/Antharas/Antharas.java` | 1192 | classic | `scheduler.rs`, `config/grand_boss.rs` |
| `ai/bosses/Baium/Baium.java` | 1060 | classic | `scheduler.rs`, `config/grand_boss.rs` |
| `ai/bosses/Core/Core.java` | 395 | classic | `world.rs`, `scheduler.rs` |
| `ai/bosses/DrChaos/DrChaos.java` | 447 | classic | `game_loop/npc/bosses/dr_chaos.rs`, `scripts/dr_chaos_talk.rs` |
| `ai/bosses/Frintezza/Frintezza.java` | 1784 | classic | `scheduler.rs`, `game_loop/npc/bosses/frintezza.rs` |
| `ai/bosses/Orfen/Orfen.java` | 505 | classic | `scheduler.rs`, `config/grand_boss.rs` |
| `ai/bosses/QueenAnt/QueenAnt.java` | 572 | classic | `config/grand_boss.rs`, `game_loop/npc/bosses/queen_ant.rs` |
| `ai/bosses/Sailren/Sailren.java` | 612 | classic | `scheduler.rs`, `game_loop/quests/ctx.rs` |
| `ai/bosses/Valakas/Valakas.java` | 1067 | classic | `world.rs`, `scheduler.rs` |
| `ai/bosses/Zaken/Zaken.java` | 1368 | classic | `config/grand_boss.rs`, `game_loop/npc/bosses/grand_boss.rs` |
| `ai/others/Abercrombie/Abercrombie.java` | 83 | ct0 | `scripts/abercrombie.rs` |
| `ai/others/ArenaManager/ArenaManager.java` | 126 | classic | `scripts/misc_npcs.rs` |
| `ai/others/Asamah/Asamah.java` | 91 | ct0 | `scripts/asamah.rs` |
| `ai/others/AttackLowLevelMonsters.java` | 104 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/BerserkerMonsters/BerserkerMonsters.java` | 141 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/BlackJudge/BlackJudge.java` | 130 | classic | `scripts/black_judge.rs` |
| `ai/others/CastleBlacksmith/CastleBlacksmith.java` | 106 | classic | `scripts/castle_services.rs` |
| `ai/others/CastleChamberlain/CastleChamberlain.java` | 1545 | classic | `game_loop/manor/mod.rs`, `scripts/castle_chamberlain.rs` |
| `ai/others/CastleCourtMagician/CastleCourtMagician.java` | 338 | missing |  |
| `ai/others/CastleMercenaryManager/CastleMercenaryManager.java` | 195 | classic | `scripts/castle_services.rs` |
| `ai/others/CastleSiegeManager/CastleSiegeManager.java` | 124 | classic | `game_loop/siege/packets.rs`, `scripts/castle_services.rs` |
| `ai/others/CastleTeleporter/CastleTeleporter.java` | 138 | classic | `scheduler.rs`, `game_loop/npc/area.rs` |
| `ai/others/CastleWarehouse/CastleWarehouse.java` | 154 | classic | `scripts/castle_services.rs` |
| `ai/others/Chests.java` | 161 | ct0 | `scripts/chests.rs` |
| `ai/others/ClanTrader/ClanTrader.java` | 165 | ct0 | `scripts/clan_trader.rs` |
| `ai/others/ClassMaster/ClassMaster.java` | 1231 | missing | `data/spawn_data.rs` |
| `ai/others/CoupleMonsters.java` | 134 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/DaggerBackAttack.java` | 100 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/Dorian/Dorian.java` | 89 | ct0 | `scripts/dorian.rs` |
| `ai/others/FairyTrees.java` | 110 | ct0 | `scripts/mob_behaviours.rs` |
| `ai/others/FleeMonsters.java` | 102 | ct0 | `scripts/mob_behaviours.rs` |
| `ai/others/GatekeeperSpirit/GatekeeperSpirit.java` | 181 | missing |  |
| `ai/others/Gordon.java` | 78 | ct0 | `scripts/area_ais.rs` (route in `game_loop/npc/walkers.rs`) |
| `ai/others/HealerTrainer/HealerTrainer.java` | 157 | missing | `game_loop/skills/enchant.rs` |
| `ai/others/HelpHero.java` | 89 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/HuntingGroundsTeleport/HuntingGroundsTeleport.java` | 164 | missing |  |
| `ai/others/Kier/Kier.java` | 80 | ct0 | `scripts/kier.rs` |
| `ai/others/ManorManager/ManorManager.java` | 211 | missing | `game_loop/manor/mod.rs` |
| `ai/others/MonumentOfHeroes/MonumentOfHeroes.java` | 162 | classic | `scripts/monument_of_heroes.rs` |
| `ai/others/NewbieHelper/NewbieHelper.java` | 141 | ct0 | `scripts/newbie_helper.rs` |
| `ai/others/NewbieTravelToken/NewbieTravelToken.java` | 127 | ct0 | `scripts/newbie_travel_token.rs` |
| `ai/others/NonLethalableNpcs.java` | 70 | ct0 | `game_loop/skills/instant.rs`, `scripts/mob_behaviours.rs` |
| `ai/others/NpcBuffers/impl/CabaleBuffer.java` | 330 | missing |  |
| `ai/others/NpcBuffers/NpcBufferAI.java` | 242 | missing |  |
| `ai/others/NpcBuffers/NpcBufferData.java` | 71 | missing |  |
| `ai/others/NpcBuffers/NpcBuffers.java` | 98 | missing |  |
| `ai/others/NpcBuffers/NpcBuffersData.java` | 144 | missing |  |
| `ai/others/NpcBuffers/NpcBufferSkillData.java` | 101 | missing |  |
| `ai/others/OracleTeleport/OracleTeleport.java` | 437 | ct0 | `scripts/oracle_teleport.rs` |
| `ai/others/PolymorphingAngel.java` | 81 | ct0 | `scripts/mob_behaviours.rs` |
| `ai/others/PolymorphingOnAttack.java` | 159 | ct0 | `scripts/mob_behaviours.rs` |
| `ai/others/SeeThroughSilentMove.java` | 71 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/SelfExplosionMonsters.java` | 95 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/Selina/Selina.java` | 170 | ct0 | `scripts/selina.rs` |
| `ai/others/Servitors/Servitors.java` | 147 | classic | `scheduler.rs`, `game_loop/servitor/ai.rs` |
| `ai/others/Servitors/SinEater.java` | 215 | classic | `scheduler.rs`, `game_loop/servitor/pet.rs` |
| `ai/others/SevenSignsDungeonGuard.java` | 227 | missing |  |
| `ai/others/SiegeGuards.java` | 287 | missing |  |
| `ai/others/Spawns/DayNightSpawns.java` | 135 | classic | `game_loop/upkeep/game_time.rs`, `game_loop/admin/spawn.rs` |
| `ai/others/Spawns/NoRandomActivity.java` | 80 | classic | `game_loop/npc/mod.rs`, `game_loop/npc/spawn_scripts.rs` |
| `ai/others/SpecialSkillMonsters.java` | 75 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/SummonPrivatesOnDeath.java` | 79 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/SymbolMaker/SymbolMaker.java` | 118 | classic | `game_loop/character/henna.rs`, `game_loop/client/bypass.rs` |
| `ai/others/TeleportToRaceTrack/TeleportToRaceTrack.java` | 127 | classic | `game_loop/quests/ctx_player.rs`, `scripts/teleport_to_race_track.rs` |
| `ai/others/TeleportWithCharm/TeleportWithCharm.java` | 105 | classic | `game_loop/quests/dispatch.rs`, `game_loop/quests/mod.rs` |
| `ai/others/TimakOrcTroopLeader.java` | 99 | ct0 | `scripts/mob_behaviours.rs` |
| `ai/others/TownPets/TownPets.java` | 129 | ct0 | `scripts/town_pets.rs` |
| `ai/others/TurekOrcs.java` | 218 | missing | needs onMoveFinished, onEventReceived/broadcastEvent and disableCoreAI |
| `ai/others/ValakasTeleporters/ValakasTeleporters.java` | 240 | classic | `world.rs`, `game_loop/npc/bosses/valakas.rs` |
| `ai/others/VarkaKetra.java` | 267 | ct0 | `scripts/varka_ketra.rs` |
| `ai/others/VillageMaster/AllianceMaster/AllianceMaster.java` | 130 | classic | `game_loop/quests/ctx_player.rs`, `scripts/alliance_master.rs` |
| `ai/others/VillageMaster/ClanMaster/ClanMaster.java` | 664 | classic | `game_loop/quests/mod.rs`, `game_loop/quests/ctx_player.rs` |
| `ai/others/VillageMaster/DarkElfChange1/DarkElfChange1.java` | 185 | classic | `scripts/dark_elf_change1.rs` |
| `ai/others/VillageMaster/DarkElfChange2/DarkElfChange2.java` | 224 | classic | `scripts/orc_dark_elf_change2.rs` |
| `ai/others/VillageMaster/DwarfBlacksmithChange1/DwarfBlacksmithChange1.java` | 195 | classic | `scripts/dwarf_change1.rs` |
| `ai/others/VillageMaster/DwarfBlacksmithChange2/DwarfBlacksmithChange2.java` | 192 | classic | `scripts/dwarf_change2.rs` |
| `ai/others/VillageMaster/DwarfWarehouseChange1/DwarfWarehouseChange1.java` | 195 | classic | `scripts/dwarf_change1.rs` |
| `ai/others/VillageMaster/DwarfWarehouseChange2/DwarfWarehouseChange2.java` | 192 | classic | `scripts/dwarf_change2.rs` |
| `ai/others/VillageMaster/ElfHumanClericChange2/ElfHumanClericChange2.java` | 274 | classic | `scripts/elf_human_change2.rs` |
| `ai/others/VillageMaster/ElfHumanFighterChange1/ElfHumanFighterChange1.java` | 386 | classic | `scripts/dark_elf_change1.rs`, `scripts/q00401_path_of_the_warrior.rs` |
| `ai/others/VillageMaster/ElfHumanFighterChange2/ElfHumanFighterChange2.java` | 547 | classic | `scripts/elf_human_change2.rs` |
| `ai/others/VillageMaster/ElfHumanWizardChange1/ElfHumanWizardChange1.java` | 356 | classic | `scripts/elf_human_change1.rs` |
| `ai/others/VillageMaster/ElfHumanWizardChange2/ElfHumanWizardChange2.java` | 347 | classic | `scripts/elf_human_change2.rs` |
| `ai/others/VillageMaster/FirstClassTransferTalk/FirstClassTransferTalk.java` | 194 | classic | `scripts/first_class_transfer_talk.rs` |
| `ai/others/VillageMaster/GuildMaster/GuildMaster.java` | 785 | ct0 |  |
| `ai/others/VillageMaster/OrcChange1/OrcChange1.java` | 279 | classic | `scripts/orc_change1.rs` |
| `ai/others/VillageMaster/OrcChange2/OrcChange2.java` | 318 | classic | `scripts/orc_dark_elf_change2.rs` |
| `ai/others/WarriorFishingBlock.java` | 173 | missing | waits on fishing (the caught-fish monsters are never spawned) |
| `ai/others/WarriorShouts.java` | 149 | ct0 | `scripts/monster_ais.rs` |
| `ai/others/WyvernManager/WyvernManager.java` | 408 | classic | `config/mod.rs`, `scripts/wyvern_manager.rs` |
| `conquerablehalls/BanditStronghold/BanditStronghold.java` | 1285 | missing |  |
| `conquerablehalls/DevastatedCastle/DevastatedCastle.java` | 186 | missing |  |
| `conquerablehalls/FortressOfResistance/FortressOfResistance.java` | 234 | missing |  |
| `conquerablehalls/FortressOfTheDead/FortressOfTheDead.java` | 238 | missing |  |
| `conquerablehalls/RainbowSpringsChateau/RainbowSpringsChateau.java` | 1514 | missing |  |
| `conquerablehalls/WildBeastReserve/WildBeastReserve.java` | 1284 | missing |  |
| `custom/BankingAutoConvert.java` | 97 | custom |  |
| `custom/DelevelManager/DelevelManager.java` | 112 | custom |  |
| `custom/EchoCrystals/EchoCrystals.java` | 169 | custom |  |
| `custom/events/CaptureTheFlag/CtF.java` | 1948 | custom |  |
| `custom/events/Deathmatch/Deathmatch.java` | 1049 | custom |  |
| `custom/events/Elpies/Elpies.java` | 366 | custom | `scripts/mob_behaviours.rs` |
| `custom/events/Race/Race.java` | 564 | classic | `scheduler.rs`, `enums.rs` |
| `custom/events/TeamVsTeam/TvT.java` | 1416 | classic | `scheduler.rs`, `world.rs` |
| `custom/events/Wedding/Wedding.java` | 254 | custom | `scripts/q00431_wedding_march.rs` |
| `custom/FactionSystem/FactionSystem.java` | 240 | custom |  |
| `custom/FakePlayers/GludioFakePlayers.java` | 162 | custom |  |
| `custom/FakePlayers/PvpFlaggingStopTask.java` | 108 | custom |  |
| `custom/FakePlayers/RandomEquipmentGenerator.java` | 641 | custom |  |
| `custom/FakePlayers/RandomFakePlayerGenerator.java` | 499 | custom |  |
| `custom/FakePlayers/RandomNameGenerator.java` | 139 | custom |  |
| `custom/MissQueen/MissQueen.java` | 161 | custom |  |
| `custom/NoblessMaster/NoblessMaster.java` | 128 | classic | `config/mod.rs`, `config/custom_pvp.rs` |
| `custom/NpcLocationInfo/NpcLocationInfo.java` | 297 | classic | `scripts/npc_location_info.rs` |
| `custom/RaidbossInfo/RaidbossInfo.java` | 126 | custom |  |
| `custom/SellBuff/SellBuffBypassHandler.java` | 604 | custom |  |
| `custom/SellBuff/SellBuffCommandHandler.java` | 96 | custom |  |
| `custom/ShadowWeapons/ShadowWeapons.java` | 103 | classic | `scripts/shadow_weapons.rs` |
| `custom/Transmog/Transmog.java` | 479 | custom |  |
| `events/Christmas/Christmas.java` | 167 | custom |  |
| `events/HeavyMedal/HeavyMedal.java` | 179 | custom |  |
| `events/L2Day/L2Day.java` | 245 | custom |  |
