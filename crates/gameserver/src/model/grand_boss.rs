//! The saved state of the grand bosses, which is loaded at boot.

#[derive(Debug, Clone)]
pub struct GrandBoss {
    pub boss_id: i32,
    pub loc_x: i32,
    pub loc_y: i32,
    pub loc_z: i32,
    pub heading: i32,
    /// In Unix milliseconds, 0 while the boss is alive.
    pub respawn_time: i64,
    pub current_hp: f64,
    pub current_mp: f64,
    /// For Antharas, Valakas and Baium: 0 alive, 1 waiting, 2 fighting, 3 dead. For the
    /// others, such as Queen Ant: 0 alive, 1 dead.
    pub status: i32,
}
