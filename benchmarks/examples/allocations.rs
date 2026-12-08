//! Reports allocation counts for representative Softfern Core operations.

use allocation_counter::{measure, AllocationInfo};
use serde::{Deserialize, Serialize};
use softfern_config::{ConfigFormat, ConfigManager, ConfigSchema};
use softfern_icons::Icon;
use softfern_ui::button::{button, ButtonVariant};
use softfern_ui::theme::Theme;

#[derive(Clone, Serialize, Deserialize)]
struct Settings {
    zoom: f32,
    theme: String,
}

impl ConfigSchema for Settings {}

fn report(name: &str, info: AllocationInfo) {
    println!(
        "{name}: allocations={} allocated_bytes={} peak_bytes={}",
        info.count_total, info.bytes_total, info.bytes_max
    );
}

fn main() {
    // Warm the allocation counter itself so its one-time setup is not
    // attributed to the first measured operation.
    let _ = measure(|| {});

    // Measure the cold icon initialization before touching the cache.
    let info = measure(|| {
        std::hint::black_box(Icon::handle(Icon::Leaf));
    });
    report("icon_handle_cold", info);

    let info = measure(|| {
        std::hint::black_box(Icon::handle(Icon::Search));
    });
    report("icon_handle_second_cold", info);

    let theme = Theme::light();

    let info = measure(|| {
        std::hint::black_box(Theme::light());
    });
    report("theme_light", info);

    let info = measure(|| {
        std::hint::black_box(theme.iced_theme());
    });
    report("theme_iced_theme", info);

    let info = measure(|| {
        std::hint::black_box(Icon::Search.svg());
    });
    report("icon_source_borrow", info);

    let info = measure(|| {
        std::hint::black_box(Icon::Search.rendered_svg("#2f7044"));
    });
    report("icon_rendered_svg", info);

    let info = measure(|| {
        std::hint::black_box(Icon::handle(Icon::Leaf));
    });
    report("icon_handle_cached", info);

    let info = measure(|| {
        let element: iced::Element<'_, ()> = button(&theme, "Save")
            .variant(ButtonVariant::Primary)
            .icon(Icon::Save)
            .into();
        std::hint::black_box(element);
    });
    report("button_build", info);

    let directory = tempfile::tempdir().unwrap();
    let manager = ConfigManager::new(
        directory.path().join("settings.json"),
        ConfigFormat::Json,
        Settings {
            zoom: 1.0,
            theme: "system".into(),
        },
    );
    let settings = Settings {
        zoom: 1.5,
        theme: "dark".into(),
    };
    manager.save(&settings).unwrap();

    let info = measure(|| {
        std::hint::black_box(manager.load().unwrap());
    });
    report("config_load_json", info);

    let info = measure(|| {
        manager.save(&settings).unwrap();
    });
    report("config_save_json", info);
}
