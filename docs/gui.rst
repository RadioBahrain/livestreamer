.. _gui:

Desktop interface (Livestreamer Studio)
=======================================

.. image:: _static/gui-stream.png
    :alt: Livestreamer Studio — stream view
    :align: center

Livestreamer has always been a command-line utility. **Livestreamer Studio**
adds a native desktop front-end written in Rust with `egui`_, without moving
any stream-extraction logic out of Python: the interface drives the very same
CLI that you use in a terminal.

Everything the CLI can do is reachable from the window:

- paste a service URL and browse every quality the matched plugin exposes
- open a stream in your player, save it to a file, or pipe it to stdout
- configure the player, proxies, TLS handling, buffering, live-edge and
  retries — the same options as :option:`--player`, :option:`--http-proxy`,
  :option:`--hls-live-edge` and friends
- inspect the plugins that are bundled with the CLI
- watch a live session log, including plugin-level debug output

Screens
-------

Stream view
^^^^^^^^^^^

.. image:: _static/gui-stream.png
    :alt: Stream view with the available qualities and the now-playing card

The stream view is the working surface. The URL bar at the top resolves a URL
through the CLI, the quality table lists every stream the plugin returned
(highest first, with the ``best``/``worst`` synonyms marked), and the
*Now playing* card keeps the plugin, stream name, player and resolved address
in view. *Session log* mirrors the CLI's own ``[cli]`` and ``[plugin.*]``
output.

Plugins view
^^^^^^^^^^^^

.. image:: _static/gui-plugins.png
    :alt: Plugin browser with filtering and per-plugin status

The plugin browser lists the bundled plugins with the services they support
and the URL patterns they match, and can be filtered as you type. The count
in the header reflects what the session actually loaded, so a side-loaded
plugin shows up here as well.

Settings view
^^^^^^^^^^^^^

.. image:: _static/gui-settings.png
    :alt: Settings grouped into playback, network, streaming and advanced cards

Settings are grouped the way people actually tune them: playback, network,
buffering, and advanced stream selection. Each control maps to a
:ref:`command-line option <cli-options>`:

==================================== ==========================================
Interface control                    CLI option
==================================== ==========================================
Player executable / arguments        :option:`--player`, :option:`--player-args`
Output (player, file, stdout)        :option:`--output`, :option:`--stdout`
Pass stream URL through              :option:`--player-passthrough`
HTTP / HTTPS proxy                   :option:`--http-proxy`, :option:`--https-proxy`
Verify TLS certificates              :option:`--http-no-ssl-verify`
Trust ``HTTP_PROXY`` / netrc         :option:`--http-ignore-env`
HLS live edge                        :option:`--hls-live-edge`
Segment download threads             :option:`--stream-segment-threads`
Stream timeout                       :option:`--stream-timeout`
Ring buffer                          :option:`--ringbuffer-size`
Retry opening stream                 :option:`--retry-open`
Retry streams every                  :option:`--retry-streams`
Stream types                         :option:`--stream-types`
Sorting excludes                     :option:`--stream-sorting-excludes`
Write subprocess error logs          :option:`--subprocess-errorlog`
Skip version check                   :option:`--no-version-check`
==================================== ==========================================

About view
^^^^^^^^^^

.. image:: _static/gui-about.png
    :alt: About view with capabilities and build commands

Building and running
--------------------

The interface is a separate Rust crate in ``gui/``. It needs a Rust toolchain
(1.74 or newer) and the Python CLI in this repository; a player such as VLC or
mpv is only needed for playback.

.. code-block:: console

    # build and start the desktop app
    $ cargo run --manifest-path gui/Cargo.toml --release

    # try the interface without fetching anything
    $ cargo run --manifest-path gui/Cargo.toml --release -- --demo

    # point the interface at a specific CLI
    $ LIVESTREAMER_BIN=/usr/local/bin/livestreamer \
      cargo run --manifest-path gui/Cargo.toml --release

On first start the app looks for the CLI in this order:

#. the ``LIVESTREAMER_BIN`` environment variable
#. a ``src/livestreamer_cli/main.py`` checkout, run as
   ``python3 -m livestreamer_cli.main``
#. an installed ``livestreamer`` executable on ``PATH``

The resolved command is shown in the *CLI bridge* card in the sidebar, so it
is always clear which binary is being driven.

How it works
------------

.. code-block:: text

    gui/src/main.rs      eframe window, 1280x820, dark theme
    gui/src/app.rs       all views, drawn with egui
    gui/src/model.rs     application state and default options
    gui/src/backend.rs   process bridge: --json, --stream-url, playback
    gui/src/theme.rs     palette, typography and icons
    gui/src/render.rs    headless rasterizer (screenshots, CI)

The bridge calls the CLI in machine-readable mode and reads its JSON:

.. code-block:: console

    $ livestreamer --json --no-version-check twitch.tv/day9tv
    {
      "streams": { ... },
      "plugin": "twitch"
    }

Because the interface is a thin presentation layer, adding a plugin or an
option to the Python side requires no GUI change. Streams are opened by
spawning ``livestreamer URL QUALITY`` with the options from the settings
panel, so playback, recording and piping behave exactly as in a terminal.

Screenshots
-----------

The images on this page are produced by the application itself, not mocked up
in a design tool. ``gui/src/render.rs`` rasterizes egui's own draw lists in
software, which means documentation can be regenerated on a machine with no
display server:

.. code-block:: console

    $ cargo run --manifest-path gui/Cargo.toml \
        --no-default-features --bin screenshot -- docs/_static

The renderer is deterministic from start to finish: it rasterizes with
``tiny-skia``, reduces the result to a 256-colour palette itself and writes the
PNG with a fixed encoder, so the command above reproduces the committed images
byte for byte on any machine. To confirm without touching the working tree,
add ``--check``:

.. code-block:: console

    $ cargo run --manifest-path gui/Cargo.toml \
        --no-default-features --bin screenshot -- --check docs/_static
    screenshots in docs/_static are up to date

That check is also an integration test (``gui/tests/screenshots.rs``) and runs
in CI next to a ``cargo check --all-targets`` of the whole desktop app, so a
stale screenshot or a compile error in the interface fails the build instead of
silently shipping.

Limitations
-----------

- Playback still happens in an external player; the preview card is a
  status surface, not a video viewport.
- The interface does not embed a browser, so services that need a login
  cookie are configured with the plugin options in
  :ref:`the command-line guide <cli>`.
- ``--demo`` fills the window with a recorded session and never touches the
  network.

.. _egui: https://github.com/emilk/egui
