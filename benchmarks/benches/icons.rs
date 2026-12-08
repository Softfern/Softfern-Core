//! Criterion benchmarks for icon source, lookup, and handle caching.

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use softfern_icons::Icon;

fn icon_svg_source(c: &mut Criterion) {
    c.bench_function("icons/source_borrow", |b| {
        b.iter(|| black_box(Icon::Search.svg()));
    });
}

fn icon_handle_cached(c: &mut Criterion) {
    // Prime the cache so this measures the steady-state lookup path.
    black_box(Icon::handle(Icon::Leaf));

    c.bench_function("icons/handle_cached", |b| {
        b.iter(|| black_box(Icon::handle(Icon::Leaf)));
    });
}

fn icon_rendered_svg(c: &mut Criterion) {
    c.bench_function("icons/rendered_svg", |b| {
        b.iter(|| black_box(Icon::Search.rendered_svg("#2f7044")));
    });
}

fn icon_name_lookup(c: &mut Criterion) {
    c.bench_function("icons/name_lookup", |b| {
        b.iter(|| black_box(Icon::from_name("search-01")));
    });
}

criterion_group!(
    icons,
    icon_svg_source,
    icon_handle_cached,
    icon_rendered_svg,
    icon_name_lookup
);
criterion_main!(icons);
