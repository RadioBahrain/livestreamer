# Livestreamer Studio

A native desktop front-end for Livestreamer, built with Rust and
[egui](https://github.com/emilk/egui). It presents the whole CLI — plugins,
quality selection, playback, buffering and network options — in a single
window, and drives the Python CLI for anything that touches the network.

```console
$ cargo run --release            # start the app
$ cargo run --release -- --demo  # explore it with a recorded session
```

## Pieces

| File | Purpose |
| --- | --- |
| `src/main.rs` | eframe window (1280×820, dark theme) |
| `src/app.rs` | sidebar, top bar and the four views |
| `src/model.rs` | application state, defaults and demo data |
| `src/backend.rs` | process bridge (`--json`, `--stream-url`, playback) |
| `src/theme.rs` | palette, typography and hand-drawn icons |
| `src/render.rs` | software rasterizer used for documentation screenshots |

## Screenshots without a display

`src/render.rs` tessellates the interface with egui and rasterizes the
triangles with `tiny-skia`, so the docs images can be regenerated in CI:

```console
$ cargo run --no-default-features --bin screenshot -- ../docs/_static
```

Rendering is deterministic — no GPU, no system fonts, and the palette
reduction plus PNG encoding happen in the binary — so that command reproduces
the committed images byte for byte. `--check` verifies this without writing:

```console
$ cargo run --no-default-features --bin screenshot -- --check ../docs/_static
```

`tests/screenshots.rs` runs the same check, and CI also compiles every target
(`cargo check --all-targets`) so the eframe window cannot break unnoticed.

The CLI is located through `LIVESTREAMER_BIN`, a `src/livestreamer_cli/main.py`
checkout (run as `python3 -m livestreamer_cli.main`), or `livestreamer` on
`PATH`.
