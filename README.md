# Livestreamer

[![PyPI](https://img.shields.io/pypi/v/livestreamer.svg?style=flat-square)](https://pypi.python.org/pypi/livestreamer)
[![Downloads](https://img.shields.io/pypi/dm/livestreamer.svg?style=flat-square)](https://pypi.python.org/pypi/livestreamer)
[![Build](https://img.shields.io/travis/chrippa/livestreamer.svg?style=flat-square)](http://travis-ci.org/chrippa/livestreamer)

Livestreamer pipes video streams from services such as Twitch, YouTube Live,
Dailymotion and UStream into a video player like [VLC](https://videolan.org/),
so you can watch without buggy, CPU-hungry browser plugins.

It consists of a **command-line utility**, a **Python library** and a
**native desktop app** — all backed by the same 79 bundled plugins.

![Livestreamer Studio — stream view](docs/_static/gui-stream.png)

## Highlights

- **79 plugins** for live and on-demand services, with a plugin system for
  adding your own.
- **Five streaming protocols** handled natively: HLS, HDS, AkamaiHD, RTMP and
  progressive HTTP.
- **Livestreamer Studio**, a native desktop front-end written in Rust with
  [egui](https://github.com/emilk/egui) — browse qualities, configure every
  option, and read the session log without leaving the window.
- **Python 3.8 – 3.12** support, including the removal of `imp` and
  `distutils` that broke earlier releases on modern interpreters.
- **Scriptable**: JSON output, direct stream URLs, subprocess command lines
  and a stable library API.

## Quickstart

```console
# pip install livestreamer
$ livestreamer twitch.tv/day9tv
[cli][info] Found matching plugin twitch for URL twitch.tv/day9tv
Available streams: audio_only, 160p (worst), 360p, 480p, 720p60, source (best)

$ livestreamer twitch.tv/day9tv best
[cli][info] Found matching plugin twitch for URL twitch.tv/day9tv
[cli][info] Opening stream: source (hls)
[cli][info] Starting player: vlc
```

Anything the CLI resolves can be inspected as JSON, which is exactly what the
desktop app consumes:

```console
$ livestreamer --json twitch.tv/day9tv
{
  "streams": { ... },
  "plugin": "twitch"
}
```

## Desktop app

Livestreamer Studio lives in [`gui/`](gui) and needs a Rust toolchain (1.74+):

```console
$ cargo run --manifest-path gui/Cargo.toml --release

# explore the interface without touching the network
$ cargo run --manifest-path gui/Cargo.toml --release -- --demo
```

It finds the CLI through `LIVESTREAMER_BIN`, a repository checkout, or an
installed `livestreamer` on `PATH`, and shows the resolved command in the
sidebar.

| Plugins | Settings |
| --- | --- |
| ![Plugin browser](docs/_static/gui-plugins.png) | ![Settings](docs/_static/gui-settings.png) |

Every option in the settings view maps one-to-one onto a command-line flag
(`--player`, `--http-proxy`, `--hls-live-edge`, `--stream-sorting-excludes`,
…), so behaviour in the window and in a terminal is identical. See the
[desktop interface guide](https://docs.livestreamer.io/gui.html) for the full
mapping and architecture.

The screenshots above are rendered by the app itself: `gui/src/render.rs`
rasterizes egui's draw lists in software, so documentation can be regenerated
on a machine without a display server.

## Documentation

- Documentation: <http://docs.livestreamer.io/>
- Desktop interface: [`docs/gui.rst`](docs/gui.rst)
- Issue tracker: <https://github.com/RadioBahrain/livestreamer/issues>
- PyPI: <https://pypi.python.org/pypi/livestreamer>

## Development

```console
# run the test suite
$ PYTHONPATH=src python -m unittest discover -s tests

# run the CLI from a checkout
$ PYTHONPATH=src python -m livestreamer_cli.main --plugins

# re-render the desktop screenshots
$ cargo run --manifest-path gui/Cargo.toml \
    --no-default-features --bin screenshot -- docs/_static

# verify the committed screenshots are exactly what the renderer produces
$ cargo run --manifest-path gui/Cargo.toml \
    --no-default-features --bin screenshot -- --check docs/_static
```

The screenshot renderer is deterministic and does its own palette reduction and
PNG encoding, so the command above reproduces the committed images byte for
byte. CI runs it with `--check` to catch any drift.

## Contributing

Bug reports and pull requests are welcome — please read
[CONTRIBUTING.rst](CONTRIBUTING.rst) first.

## License

Simplified BSD. See [LICENSE](LICENSE).
