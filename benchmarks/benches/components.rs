//! Criterion benchmarks for shared component construction.

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use softfern_icons::Icon;
use softfern_ui::button::{button, ButtonVariant};
use softfern_ui::components::icon_button;
use softfern_ui::theme::Theme;

fn button_build(c: &mut Criterion) {
    let theme = Theme::light();

    c.bench_function("components/button", |b| {
        b.iter(|| {
            let element: iced::Element<'_, ()> = button(&theme, "Save")
                .variant(ButtonVariant::Primary)
                .icon(Icon::Save)
                .into();
            black_box(element);
        });
    });
}

fn icon_button_build(c: &mut Criterion) {
    let theme = Theme::light();

    c.bench_function("components/icon_button", |b| {
        b.iter(|| {
            let element: iced::Element<'_, ()> = icon_button(&theme, Icon::Settings)
                .tooltip("Settings")
                .into();
            black_box(element);
        });
    });
}

fn page_build(c: &mut Criterion) {
    let theme = Theme::light();

    c.bench_function("components/page", |b| {
        b.iter(|| {
            let element: iced::Element<'_, ()> =
                softfern_ui::page(&theme, iced::widget::text("Benchmark content")).into();
            black_box(element);
        });
    });
}

criterion_group!(components, button_build, icon_button_build, page_build);
criterion_main!(components);
