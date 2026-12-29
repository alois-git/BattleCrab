//! `GrandBoss.ini`: how many hours after its death each grand boss comes back, plus or
//! minus a random time.

use commons::config::PropertiesParser;

const GRAND_BOSS_CONFIG_FILE: &str = "config/GrandBoss.ini";

/// One boss's respawn window, in hours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RespawnWindow {
    pub interval_hours: i32,
    pub random_hours: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrandBossConfig {
    pub antharas: RespawnWindow,
    /// `AntharasWaitTime`: how many minutes after the first group Antharas appears.
    pub antharas_wait_minutes: i32,
    /// `AntharasRecognizeHero`: Antharas speaks to a hero he sees.
    pub antharas_recognizes_hero: bool,
    pub valakas: RespawnWindow,
    /// `ValakasWaitTime`: how many minutes after the first player Valakas appears.
    pub valakas_wait_minutes: i32,
    /// `ValakasRecognizeHero`: Valakas mocks a hero in his lair.
    pub valakas_recognizes_hero: bool,
    pub baium: RespawnWindow,
    /// `BaiumRecognizeHero`: Baium mocks a hero on his roof.
    pub baium_recognizes_hero: bool,
    pub core: RespawnWindow,
    pub orfen: RespawnWindow,
    pub queen_ant: RespawnWindow,
    pub zaken: RespawnWindow,
    pub frintezza: RespawnWindow,
    pub sailren: RespawnWindow,
}

impl Default for GrandBossConfig {
    fn default() -> Self {
        Self {
            antharas: RespawnWindow {
                interval_hours: 264,
                random_hours: 72,
            },
            antharas_wait_minutes: 30,
            antharas_recognizes_hero: true,
            valakas: RespawnWindow {
                interval_hours: 264,
                random_hours: 72,
            },
            valakas_wait_minutes: 20,
            valakas_recognizes_hero: true,
            baium: RespawnWindow {
                interval_hours: 120,
                random_hours: 8,
            },
            baium_recognizes_hero: true,
            core: RespawnWindow {
                interval_hours: 60,
                random_hours: 8,
            },
            orfen: RespawnWindow {
                interval_hours: 48,
                random_hours: 8,
            },
            queen_ant: RespawnWindow {
                interval_hours: 36,
                random_hours: 8,
            },
            zaken: RespawnWindow {
                interval_hours: 60,
                random_hours: 8,
            },
            frintezza: RespawnWindow {
                interval_hours: 48,
                random_hours: 24,
            },
            sailren: RespawnWindow {
                interval_hours: 36,
                random_hours: 24,
            },
        }
    }
}

impl GrandBossConfig {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(base: &str) -> Self {
        let d = Self::default();
        let p = PropertiesParser::load_rel(base, GRAND_BOSS_CONFIG_FILE);
        let w = |name: &str, def: RespawnWindow| RespawnWindow {
            interval_hours: p.get_int(&format!("IntervalOf{name}Spawn"), def.interval_hours),
            random_hours: p.get_int(&format!("RandomOf{name}Spawn"), def.random_hours),
        };
        Self {
            antharas: w("Antharas", d.antharas),
            antharas_wait_minutes: p.get_int("AntharasWaitTime", d.antharas_wait_minutes),
            antharas_recognizes_hero: p
                .get_bool("AntharasRecognizeHero", d.antharas_recognizes_hero),
            valakas: w("Valakas", d.valakas),
            valakas_wait_minutes: p.get_int("ValakasWaitTime", d.valakas_wait_minutes),
            valakas_recognizes_hero: p.get_bool("ValakasRecognizeHero", d.valakas_recognizes_hero),
            baium: w("Baium", d.baium),
            baium_recognizes_hero: p.get_bool("BaiumRecognizeHero", d.baium_recognizes_hero),
            core: w("Core", d.core),
            orfen: w("Orfen", d.orfen),
            queen_ant: w("QueenAnt", d.queen_ant),
            zaken: w("Zaken", d.zaken),
            frintezza: w("Frintezza", d.frintezza),
            sailren: w("Sailren", d.sailren),
        }
    }

    /// The respawn time of a boss, or `None` for an NPC that is not in the file.
    pub fn window_for(&self, boss_npc_id: i32) -> Option<RespawnWindow> {
        Some(match boss_npc_id {
            29019 => self.antharas,
            29028 => self.valakas,
            29020 => self.baium,
            29006 => self.core,
            29014 => self.orfen,
            29001 => self.queen_ant,
            29022 => self.zaken,
            29045 => self.frintezza,
            _ => return None,
        })
    }
}
