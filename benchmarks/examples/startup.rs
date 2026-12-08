//! Reports cold library initialization timings from a fresh process.

use std::time::Instant;

use softfern_config::{ConfigFormat, ConfigManager, ConfigSchema};
use softfern_icons::Icon;
use softfern_ui::theme::Theme;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
struct Settings {
    #[serde(default)]
    zoom: f32,
}

impl ConfigSchema for Settings {}

fn main() {
    let start = Instant::now();

    let theme = Theme::light();
    let theme_elapsed = start.elapsed();

    let icon_start = Instant::now();
    let handle = Icon::Leaf.handle();
    let icon_elapsed = icon_start.elapsed();

    let config_start = Instant::now();
    let directory = std::env::temp_dir().join("softfern-benchmark-startup");
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let manager = ConfigManager::new(
        directory.join("settings.json"),
        ConfigFormat::Json,
        Settings::default(),
    );
    let loaded = manager.load().unwrap();
    let config_elapsed = config_start.elapsed();

    println!(
        "theme_light_us={:.3}",
        theme_elapsed.as_secs_f64() * 1_000_000.0
    );
    println!(
        "first_icon_handle_us={:.3}",
        icon_elapsed.as_secs_f64() * 1_000_000.0
    );
    println!(
        "first_config_load_us={:.3}",
        config_elapsed.as_secs_f64() * 1_000_000.0
    );
    println!(
        "total_library_init_us={:.3}",
        start.elapsed().as_secs_f64() * 1_000_000.0
    );
    println!("theme_mode={:?}", theme.mode);
    println!("icon_handle_id={}", handle.id());
    println!("loaded_zoom={}", loaded.config.zoom);
}
