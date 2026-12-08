//! Criterion benchmarks for theme construction and derived resources.

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use softfern_ui::theme::{
    Accessibility, ControlSize, MotionToken, RadiusToken, Space, TextRole, Theme, ThemeMode,
    ThemePreference,
};

fn theme_construction(c: &mut Criterion) {
    c.bench_function("theme/light", |b| {
        b.iter(|| black_box(Theme::light()));
    });
    c.bench_function("theme/dark", |b| {
        b.iter(|| black_box(Theme::dark()));
    });
    c.bench_function("theme/resolve", |b| {
        b.iter(|| black_box(Theme::resolve(ThemePreference::System, ThemeMode::Dark)));
    });
    c.bench_function("theme/with_accent", |b| {
        b.iter(|| black_box(Theme::light().with_accent(iced::Color::from_rgb(0.14, 0.42, 0.63))));
    });
}

fn theme_derived_resources(c: &mut Criterion) {
    let theme = Theme::light();

    c.bench_function("theme/token_accessors", |b| {
        b.iter(|| {
            black_box((
                theme.space(Space::Md),
                theme.radius(RadiusToken::Md),
                theme.control_height(ControlSize::Medium),
                theme.control_icon_size(ControlSize::Medium),
                theme.font_size(TextRole::Body),
                theme.animation(MotionToken::Normal),
                theme.ui_palette(),
            ));
        });
    });

    c.bench_function("theme/iced_theme", |b| {
        b.iter(|| black_box(theme.iced_theme()));
    });

    c.bench_function("theme/accessibility_normalized", |b| {
        b.iter(|| {
            black_box(
                Accessibility {
                    text_scale: 99.0,
                    ..Accessibility::default()
                }
                .normalized(),
            )
        });
    });
}

criterion_group!(theme, theme_construction, theme_derived_resources);
criterion_main!(theme);
