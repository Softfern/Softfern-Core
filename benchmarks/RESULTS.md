# Benchmark results: 0.1.0 baseline vs 0.1.1

These results come from one Windows 11 machine, release profile, Criterion 0.8
with `--warm-up-time 1 --measurement-time 2`. Treat differences under roughly
10% as noise. Each number is the Criterion median. Reproduce with:

```text
cargo bench -p softfern-benchmarks
cargo run -p softfern-benchmarks --release --example allocations
cargo run -p softfern-benchmarks --release --example startup
```

The baseline is commit `be1a0a7`. The baseline run used the same benchmark
sources, with the icon and config benchmarks that exist in both trees.

## What changed in 0.1.1

- `softfern-icons`: each icon's Iced handle is created on first use, instead of
  all 96 at once on the first call. The lookup table is a const-initialized
  static array, so no initializer runs.
- `softfern-config`: `DebouncedSaver` and the optional `async` feature are new.
  They add code paths. They do not change the synchronous load or save code.

Theme resolution and component construction code did not change, so their
numbers are expected to match the baseline within noise.

## Icons: cold start and allocations

| Measurement | 0.1.0 | 0.1.1 |
| --- | --- | --- |
| First icon handle, allocations | 97 | 1 |
| First icon handle, bytes allocated | 7,824 | 48 |
| First icon handle, wall time (single run) | 114 µs | 23 µs |
| Second icon handle, allocations | 0 | 1 |

The single-run wall time is one sample from a fresh process; it is not a
Criterion median. The second-icon row shows that every icon now pays its own
one-time handle cost on first use, which is the intended trade-off.

## Icons: steady state

| Benchmark | 0.1.0 | 0.1.1 |
| --- | --- | --- |
| `icons/handle_cached` | 24.6 ns | 15.5 ns |
| `icons/source_borrow` | 8.4 ns | 7.1 ns |
| `icons/rendered_svg` | 365 ns | 336 ns |
| `icons/name_lookup` | 9.2 ns | 10.1 ns |

Only `icons/handle_cached` plausibly reflects the code change; the others are
within noise.

## Theme

| Benchmark | 0.1.0 | 0.1.1 |
| --- | --- | --- |
| `theme/light` | 42.7 ns | 37.7 ns |
| `theme/dark` | 46.8 ns | 41.9 ns |
| `theme/token_accessors` | 10.8 ns | 8.7 ns |
| `theme/iced_theme` | 20.4 µs | 16.1 µs |

No theme code changed. Theme construction is already a few dozen nanoseconds
with no heap allocation (`theme/light` allocates 0 bytes). `theme/iced_theme`
is the largest theme cost, at about 16 µs per call. It is not cached, so an
application that calls it on every redraw should store the result.

## Configuration

| Benchmark | 0.1.0 | 0.1.1 |
| --- | --- | --- |
| `config/JSON/load` | 133 µs | 113 µs |
| `config/JSON/save` | 2.85 ms | 2.75 ms |
| `config/TOML/load` | 144 µs | 136 µs |
| `config/TOML/save` | 3.67 ms | 2.78 ms |

No load or save code changed, so these differences are noise. Saving is
dominated by the durable write (`sync_all` plus an atomic rename), which the
crate keeps deliberately.

New in 0.1.1:

| Benchmark | Time | Notes |
| --- | --- | --- |
| `config/debounced_schedule` | 3.2 µs | Cost on the caller's thread per `schedule` call |
| `config/async_load` | 272 µs | Includes spawning a worker thread for each call |

`schedule` is about 850 times cheaper than a synchronous save on the caller's
thread, which is what keeps the UI responsive during rapid changes. `async_load`
is slower than the synchronous load (272 µs against 113 µs) because each call
spawns a thread. Its benefit is that the caller does not block, not raw speed.

## Allocations (per operation, steady state)

| Operation | 0.1.0 | 0.1.1 |
| --- | --- | --- |
| `theme_light` | 0 | 0 |
| `icon_handle_cached` | 0 | 0 |
| `icon_rendered_svg` | 1 (420 B) | 1 (420 B) |
| `button_build` | 10 (1,256 B) | 11 (1,304 B) |
| `config_load_json` | 6 (800 B) | 6 (800 B) |
| `config_save_json` | 14 (1,533 B) | 14 (1,533 B) |

`button_build` gains one allocation in 0.1.1 because its `Save` icon handle is
created on first use inside the measurement. Previously all icon handles were
created before any measurement ran. The cost is one-time per icon.

## Not measured

- Memory footprint of the whole process, and wall-clock application startup,
  beyond the single-run library initialization figure above.
- Behaviour on Linux and macOS. These results are from Windows only.
- Rendering in a real Iced window; the component benchmarks build element trees
  without drawing them.
