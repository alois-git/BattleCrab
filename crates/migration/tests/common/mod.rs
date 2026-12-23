use sea_orm_migration::MigratorTrait;

/// How many steps `Migrator::down` takes to undo the migration `name` and
/// every migration after it. Counting by name keeps a test right when a new
/// migration is added: `steps_back_through("m20261219_000001_ct0_karma")` is 6
/// while five migrations follow the karma one, and 7 once a sixth is added.
pub fn steps_back_through(name: &str) -> u32 {
    let names: Vec<String> = migration::Migrator::migrations()
        .iter()
        .map(|m| m.name().to_string())
        .collect();
    let index = names
        .iter()
        .position(|n| n == name)
        .unwrap_or_else(|| panic!("no migration named {name}"));
    (names.len() - index) as u32
}
