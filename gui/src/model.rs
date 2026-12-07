//! Application state for the studio window.

use std::sync::mpsc::Receiver;

use crate::backend::FetchOutcome;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Stream,
    Plugins,
    Settings,
    About,
}

impl View {
    pub fn label(self) -> &'static str {
        match self {
            View::Stream => "Stream",
            View::Plugins => "Plugins",
            View::Settings => "Settings",
            View::About => "About",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    Player,
    File,
    Stdout,
}

impl OutputMode {
    pub fn label(self) -> &'static str {
        match self {
            OutputMode::Player => "Play in player",
            OutputMode::File => "Save to file",
            OutputMode::Stdout => "Pipe to stdout",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Debug,
    Warn,
    Error,
}

pub struct LogLine {
    pub time: String,
    pub level: Level,
    pub module: String,
    pub text: String,
}

impl LogLine {
    pub fn info(module: &str, text: impl Into<String>) -> Self {
        Self::new(Level::Info, module, text)
    }
    pub fn debug(module: &str, text: impl Into<String>) -> Self {
        Self::new(Level::Debug, module, text)
    }
    pub fn warn(module: &str, text: impl Into<String>) -> Self {
        Self::new(Level::Warn, module, text)
    }
    pub fn error(module: &str, text: impl Into<String>) -> Self {
        Self::new(Level::Error, module, text)
    }
    fn new(level: Level, module: &str, text: impl Into<String>) -> Self {
        Self {
            time: String::new(),
            level,
            module: module.to_string(),
            text: text.into(),
        }
    }
}

pub struct StreamRow {
    pub name: String,
    pub protocol: String,
    pub quality: String,
    pub bitrate: String,
    pub note: String,
    pub best: bool,
}

pub struct NowPlaying {
    pub stream: String,
    pub player: String,
    pub protocol: String,
    pub address: String,
    pub started: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PluginStatus {
    Stable,
    Beta,
    Broken,
}

pub struct PluginRow {
    pub module: &'static str,
    pub service: &'static str,
    pub handles: &'static str,
    pub status: PluginStatus,
}

#[derive(Clone)]
pub struct Settings {
    pub player: String,
    pub player_args: String,
    pub output_mode: OutputMode,
    pub output_path: String,
    pub http_proxy: String,
    pub https_proxy: String,
    pub hls_live_edge: u32,
    pub segment_threads: u32,
    pub stream_timeout: u32,
    pub ringbuffer_mb: u32,
    pub retry_open: u32,
    pub retry_streams: u32,
    pub stream_types: String,
    pub sorting_excludes: String,
    pub passthrough: bool,
    pub trust_env: bool,
    pub ssl_verify: bool,
    pub no_version_check: bool,
    pub subprocess_errorlog: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            player: "vlc".to_string(),
            player_args: "{filename}".to_string(),
            output_mode: OutputMode::Player,
            output_path: "recording.ts".to_string(),
            http_proxy: String::new(),
            https_proxy: String::new(),
            hls_live_edge: 3,
            segment_threads: 1,
            stream_timeout: 60,
            ringbuffer_mb: 16,
            retry_open: 3,
            retry_streams: 0,
            stream_types: "rtmp,hls,hds,http".to_string(),
            sorting_excludes: String::new(),
            passthrough: false,
            trust_env: true,
            ssl_verify: true,
            no_version_check: true,
            subprocess_errorlog: false,
        }
    }
}

pub enum FetchState {
    Idle,
    Fetching,
    Ready,
    Failed(String),
}

pub struct Studio {
    pub view: View,
    pub url: String,
    pub plugin: Option<String>,
    pub streams: Vec<StreamRow>,
    pub selected: usize,
    pub settings: Settings,
    pub log: Vec<LogLine>,
    pub plugins: Vec<PluginRow>,
    pub plugin_filter: String,
    pub state: FetchState,
    pub playing: Option<NowPlaying>,
    pub cli: String,
    pub status_note: String,
    pub demo: bool,
    pub pending: Option<Receiver<FetchOutcome>>,
}

impl Default for Studio {
    fn default() -> Self {
        Self::new()
    }
}

impl Studio {
    /// Empty application state wired to the real CLI.
    pub fn new() -> Self {
        let cli = crate::backend::detect_cli();
        Self {
            view: View::Stream,
            url: String::new(),
            plugin: None,
            streams: Vec::new(),
            selected: 0,
            settings: Settings::default(),
            log: vec![
                LogLine::info(
                    "cli",
                    format!("Livestreamer Studio starting · CLI: {}", cli.display()),
                ),
                LogLine::info(
                    "cli",
                    "Ready. Paste a stream URL to fetch available qualities.",
                ),
            ],
            plugins: plugin_rows(),
            plugin_filter: String::new(),
            state: FetchState::Idle,
            playing: None,
            cli: cli.display(),
            status_note: String::new(),
            demo: false,
            pending: None,
        }
    }

    /// Populated state used for documentation screenshots and for
    /// `--demo`, which lets you explore the interface without a network.
    pub fn sample() -> Self {
        let mut app = Self::new();
        app.demo = true;
        app.view = View::Stream;
        app.url = "twitch.tv/day9tv".to_string();
        app.plugin = Some("twitch".to_string());
        app.state = FetchState::Ready;
        app.streams = vec![
            StreamRow {
                name: "source".into(),
                protocol: "hls".into(),
                quality: "1080p60".into(),
                bitrate: "6.2 Mbps".into(),
                note: "best".into(),
                best: true,
            },
            StreamRow {
                name: "720p60".into(),
                protocol: "hls".into(),
                quality: "1280×720".into(),
                bitrate: "3.4 Mbps".into(),
                note: String::new(),
                best: false,
            },
            StreamRow {
                name: "480p".into(),
                protocol: "hls".into(),
                quality: "852×480".into(),
                bitrate: "1.1 Mbps".into(),
                note: String::new(),
                best: false,
            },
            StreamRow {
                name: "360p".into(),
                protocol: "hls".into(),
                quality: "640×360".into(),
                bitrate: "620 Kbps".into(),
                note: String::new(),
                best: false,
            },
            StreamRow {
                name: "160p".into(),
                protocol: "hls".into(),
                quality: "284×160".into(),
                bitrate: "210 Kbps".into(),
                note: "worst".into(),
                best: false,
            },
            StreamRow {
                name: "audio_only".into(),
                protocol: "hls".into(),
                quality: "AAC audio".into(),
                bitrate: "128 Kbps".into(),
                note: String::new(),
                best: false,
            },
        ];
        app.selected = 0;
        app.playing = Some(NowPlaying {
            stream: "source".into(),
            player: "vlc".into(),
            protocol: "hls".into(),
            address: "https://video-edge-cph3.akamaized.net/hls/live/…/index.m3u8".into(),
            started: "00:18:42".into(),
        });
        app.log = vec![
            LogLine {
                time: "12:04:16".into(),
                level: Level::Info,
                module: "cli".into(),
                text: "Livestreamer 1.12.2 · plugin directory loaded (79 plugins)".into(),
            },
            LogLine {
                time: "12:04:21".into(),
                level: Level::Info,
                module: "cli".into(),
                text: "Found matching plugin twitch for URL twitch.tv/day9tv".into(),
            },
            LogLine {
                time: "12:04:21".into(),
                level: Level::Debug,
                module: "plugin.twitch".into(),
                text: "Accessing API: https://gql.twitch.tv/gql (stream metadata)".into(),
            },
            LogLine {
                time: "12:04:22".into(),
                level: Level::Info,
                module: "cli".into(),
                text:
                    "Available streams: audio_only, 160p (worst), 360p, 480p, 720p60, source (best)"
                        .into(),
            },
            LogLine {
                time: "12:04:29".into(),
                level: Level::Info,
                module: "cli".into(),
                text: "Opening stream: source (hls)".into(),
            },
            LogLine {
                time: "12:04:29".into(),
                level: Level::Info,
                module: "cli".into(),
                text: "Starting player: vlc {filename}".into(),
            },
            LogLine {
                time: "12:04:30".into(),
                level: Level::Warn,
                module: "cli".into(),
                text: "Pre-buffering took 640 ms — consider --hls-live-edge 4".into(),
            },
            LogLine {
                time: "12:04:31".into(),
                level: Level::Info,
                module: "cli".into(),
                text: "Streaming at 6.2 Mbps · 1080p60 · dropped frames 0".into(),
            },
        ];
        app
    }
}

pub fn plugin_rows() -> Vec<PluginRow> {
    vec![
        PluginRow {
            module: "twitch",
            service: "Twitch",
            handles: "twitch.tv/*, player.twitch.tv/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "youtube",
            service: "YouTube Live",
            handles: "youtube.com/*, youtu.be/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "dailymotion",
            service: "Dailymotion",
            handles: "dailymotion.com/*, dai.ly/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "ustreamtv",
            service: "UStream",
            handles: "ustream.tv/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "livestream",
            service: "Livestream",
            handles: "livestream.com/*, new.livestream.com/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "crunchyroll",
            service: "Crunchyroll",
            handles: "crunchyroll.com/*",
            status: PluginStatus::Beta,
        },
        PluginRow {
            module: "nhkworld",
            service: "NHK World",
            handles: "nhk.or.jp/nhkworld/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "svtplay",
            service: "SVT Play",
            handles: "svtplay.se/*, svtflow.se/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "nrk",
            service: "NRK",
            handles: "nrk.no/*, tv.nrk.no/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "filmon",
            service: "FilmOn",
            handles: "filmon.com/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "picarto",
            service: "Picarto",
            handles: "picarto.tv/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "beam",
            service: "Beam",
            handles: "beam.pro/*",
            status: PluginStatus::Beta,
        },
        PluginRow {
            module: "hitbox",
            service: "Hitbox",
            handles: "hitbox.tv/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "afreecatv",
            service: "AfreecaTV",
            handles: "afreeca.tv/*, afreecatv.com.tw/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "douyutv",
            service: "DouyuTV",
            handles: "douyutv.com/*, douyu.com/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "goodgame",
            service: "GoodGame",
            handles: "goodgame.ru/channel/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "mlgtv",
            service: "Major League Gaming",
            handles: "mlg.tv/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "azubutv",
            service: "Azubu",
            handles: "azubu.tv/*",
            status: PluginStatus::Broken,
        },
        PluginRow {
            module: "gaminglive",
            service: "GamingLive",
            handles: "gaminglive.tv/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "viasat",
            service: "Viasat",
            handles: "viasat.se/*, viasat.dk/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "tv4play",
            service: "TV4 Play",
            handles: "tv4play.se/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "ard_live",
            service: "ARD Live",
            handles: "ard.de/*, daserste.de/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "artetv",
            service: "Arte TV",
            handles: "arte.tv/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "zdf_mediathek",
            service: "ZDF Mediathek",
            handles: "zdf.de/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "younow",
            service: "YouNow",
            handles: "younow.com/*",
            status: PluginStatus::Stable,
        },
        PluginRow {
            module: "streamupcom",
            service: "Streamup",
            handles: "streamup.com/*",
            status: PluginStatus::Beta,
        },
    ]
}
