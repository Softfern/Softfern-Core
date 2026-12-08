//! Criterion benchmarks for configuration loading and saving.

use std::hint::black_box;

use std::time::Duration;

use criterion::{criterion_group, criterion_main, Criterion};
use serde::{Deserialize, Serialize};
use softfern_config::{ConfigFormat, ConfigManager, ConfigSchema, DebouncedSaver};

#[derive(Clone, Serialize, Deserialize)]
struct Settings {
    #[serde(default)]
    zoom: f32,
    #[serde(default)]
    theme: String,
    #[serde(default)]
    recent_files: Vec<String>,
}

impl ConfigSchema for Settings {}

impl Default for Settings {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            theme: "system".into(),
            recent_files: (0..16).map(|index| format!("note-{index}.md")).collect(),
        }
    }
}

fn manager(format: ConfigFormat, path: &std::path::Path) -> ConfigManager<Settings> {
    ConfigManager::new(
        path.join(format!("settings.{}", format.extension())),
        format,
        Settings::default(),
    )
}

fn config_formats(c: &mut Criterion) {
    for format in [ConfigFormat::Json, ConfigFormat::Toml] {
        let directory = tempfile::tempdir().unwrap();
        let manager = manager(format, directory.path());
        let settings = Settings::default();
        manager.save(&settings).unwrap();

        let load_name = format!("config/{format}/load");
        c.bench_function(&load_name, |b| {
            b.iter(|| black_box(manager.load().unwrap()));
        });

        let save_name = format!("config/{format}/save");
        c.bench_function(&save_name, |b| {
            b.iter(|| {
                black_box(manager.save(&settings)).unwrap();
            });
        });

        manager.load().unwrap();
    }
}

fn config_io(c: &mut Criterion) {
    let directory = tempfile::tempdir().unwrap();

    c.bench_function("config/manager_creation", |b| {
        b.iter(|| black_box(manager(ConfigFormat::Json, directory.path())));
    });
}

fn config_background(c: &mut Criterion) {
    let directory = tempfile::tempdir().unwrap();
    let manager = manager(ConfigFormat::Json, directory.path());
    manager.save(&Settings::default()).unwrap();

    // The UI thread only pays for scheduling; the write happens later on the
    // writer thread. Long delay means no write occurs during the measurement.
    let saver = DebouncedSaver::new(manager.clone(), Duration::from_secs(3600)).unwrap();
    c.bench_function("config/debounced_schedule", |b| {
        b.iter(|| saver.schedule(black_box(Settings::default())));
    });
    drop(saver);

    c.bench_function("config/async_load", |b| {
        b.iter(|| black_box(futures_lite::future::block_on(manager.load_async())).unwrap());
    });
}

criterion_group!(config, config_formats, config_io, config_background);
criterion_main!(config);
