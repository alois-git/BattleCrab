//! Every setting that the server reads must be in the shipped `.ini` files.
//!
//! A missing setting only logs a warning at boot and uses a default from the code, which
//! may not be what the operator wants. `HexId`, `IpConfig` and the settings of the login
//! link are not checked, because they depend on the installation.

use std::sync::{Arc, Mutex};

use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};

const DIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../dist/game/");

/// A small `Subscriber` that keeps the messages of warnings and errors, so that the crate
/// does not need `tracing-subscriber`.
#[derive(Default, Clone)]
struct WarnSink(Arc<Mutex<Vec<String>>>);

struct MessageOnly<'a>(&'a mut String);

impl Visit for MessageOnly<'_> {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            *self.0 = format!("{value:?}");
        }
    }
}

impl Subscriber for WarnSink {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::Id {
        tracing::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::Id, _: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _: &tracing::Id, _: &tracing::Id) {}
    fn event(&self, event: &Event<'_>) {
        // `Level` orders inverted: TRACE is "greater" than WARN.
        if *event.metadata().level() > Level::WARN {
            return;
        }
        let mut message = String::new();
        event.record(&mut MessageOnly(&mut message));
        self.0.lock().unwrap().push(message);
    }
    fn enter(&self, _: &tracing::Id) {}
    fn exit(&self, _: &tracing::Id) {}
}

#[test]
fn the_shipped_configs_load_without_a_single_warning() {
    let sink = WarnSink::default();
    let captured = sink.0.clone();

    tracing::subscriber::with_default(sink, || {
        use gameserver::config::*;

        let _ = GeneralConfig::load_from(DIST);
        let _ = CharacterConfig::load_from(DIST);
        let _ = GrandBossConfig::load_from(DIST);
        let _ = ChatFilterConfig::load_from(DIST);
        let _ = AutoPlayConfig::load_from(DIST);
        let _ = AutoPotionsConfig::load_from(DIST);
        let _ = ChampionConfig::load_from(DIST);
        let _ = CommunityBoardConfig::load_from(DIST);
        let _ = DualboxConfig::load_from(DIST);
        let _ = FeatureConfig::load_from(DIST);
        let _ = FloodProtectorsConfig::load_from(DIST);
        let _ = GeoEngineConfig::load_from(DIST);
        let _ = AllowedRacesConfig::load_from(DIST);
        let _ = BankingConfig::load_from(DIST);
        let _ = BossAnnouncementsConfig::load_from(DIST);
        let _ = CustomMailConfig::load_from(DIST);
        let _ = CustomMiscConfig::load_from(DIST);
        let _ = CustomNpcConfig::load_from(DIST);
        let _ = PvpRewardConfig::load_from(DIST);
        let _ = PvpTitleColorConfig::load_from(DIST);
        let _ = RandomSpawnsConfig::load_from(DIST);
        let _ = NpcConfig::load_from(DIST);
        let _ = OfflineTradeConfig::load_from(DIST);
        let _ = PremiumConfig::load_from(DIST);
        let _ = SellBuffsConfig::load_from(DIST);
        let _ = RatesConfig::load_from(DIST);
        let _ = SecurityConfig::load_from(DIST);
        let _ = ServerConfig::load_from(DIST);
        let _ = ConquerableHallSiegeConfig::load_from(DIST);
        let _ = OlympiadConfig::load_from(DIST);
        let _ = PvpConfig::load_from(DIST);
        let _ = network::NetworkConfig::load_from(DIST);
    });

    let warnings = captured.lock().unwrap().clone();
    assert!(
        warnings.is_empty(),
        "{} config warning(s) loading the shipped dist — either the .ini is \
         missing a key the code reads, or the code should stop reading it:\n  {}",
        warnings.len(),
        warnings.join("\n  ")
    );
}
