//! Thin bridge between the egui interface and the `livestreamer` CLI.
//!
//! The studio never re-implements stream extraction: it invokes the Python
//! CLI in machine-readable mode (`--json`, `--stream-url`) and turns the
//! result into interface state. That keeps the GUI and the CLI in sync, so
//! every plugin and option added to the CLI is available here too.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::model::{OutputMode, Settings, StreamRow};

#[derive(Clone)]
pub struct Cli {
    pub program: String,
    pub prefix: Vec<String>,
    pub python_path: Option<PathBuf>,
}

impl Cli {
    pub fn command(&self) -> Command {
        let mut cmd = Command::new(&self.program);
        cmd.args(&self.prefix);
        if let Some(path) = &self.python_path {
            cmd.env("PYTHONPATH", path);
        }
        cmd.env("PYTHONIOENCODING", "utf-8");
        cmd
    }

    /// Human-readable invocation, shown in the interface and the docs.
    pub fn display(&self) -> String {
        let mut parts = vec![self.program.clone()];
        parts.extend(self.prefix.iter().cloned());
        parts.join(" ")
    }
}

/// Locate the CLI: an explicit `LIVESTREAMER_BIN`, a checkout of this
/// repository, or an installed `livestreamer` entry point.
pub fn detect_cli() -> Cli {
    if let Ok(bin) = std::env::var("LIVESTREAMER_BIN") {
        if !bin.trim().is_empty() {
            return Cli {
                program: bin,
                prefix: Vec::new(),
                python_path: None,
            };
        }
    }

    if let Some(src) = find_repo_src() {
        return Cli {
            program: "python3".to_string(),
            prefix: vec!["-m".to_string(), "livestreamer_cli.main".to_string()],
            python_path: Some(src),
        };
    }

    Cli {
        program: "livestreamer".to_string(),
        prefix: Vec::new(),
        python_path: None,
    }
}

fn find_repo_src() -> Option<PathBuf> {
    let mut dir = std::env::current_dir().ok()?;
    loop {
        let candidate = dir.join("src").join("livestreamer_cli").join("main.py");
        if candidate.is_file() {
            return Some(dir.join("src"));
        }
        if !dir.pop() {
            return None;
        }
    }
}

pub struct FetchOutcome {
    pub plugin: Option<String>,
    pub streams: Vec<StreamRow>,
    pub error: Option<String>,
    pub raw_log: String,
}

/// Arguments shared by every invocation, derived from the settings panel.
fn common_args(args: &mut Vec<String>, settings: &Settings) {
    args.push("--no-version-check".to_string());
    if !settings.http_proxy.trim().is_empty() {
        args.push("--http-proxy".to_string());
        args.push(settings.http_proxy.clone());
    }
    if !settings.https_proxy.trim().is_empty() {
        args.push("--https-proxy".to_string());
        args.push(settings.https_proxy.clone());
    }
    if !settings.trust_env {
        args.push("--http-ignore-env".to_string());
    }
    if !settings.ssl_verify {
        args.push("--http-no-ssl-verify".to_string());
    }
    if settings.hls_live_edge != 3 {
        args.push("--hls-live-edge".to_string());
        args.push(settings.hls_live_edge.to_string());
    }
    if settings.segment_threads != 1 {
        args.push("--stream-segment-threads".to_string());
        args.push(settings.segment_threads.to_string());
    }
    if !settings.stream_types.trim().is_empty() {
        args.push("--stream-types".to_string());
        args.push(settings.stream_types.clone());
    }
    if !settings.sorting_excludes.trim().is_empty() {
        args.push("--stream-sorting-excludes".to_string());
        args.push(settings.sorting_excludes.clone());
    }
}

/// Fetch the available streams for `url`. Blocking; call from a worker thread.
pub fn fetch(cli: &Cli, url: &str, settings: &Settings) -> FetchOutcome {
    let mut args: Vec<String> = Vec::new();
    args.push("--json".to_string());
    common_args(&mut args, settings);
    args.push(url.to_string());

    let output = cli.command().args(&args).output();
    let output = match output {
        Ok(output) => output,
        Err(err) => {
            return FetchOutcome {
                plugin: None,
                streams: Vec::new(),
                error: Some(format!("Could not run `{}`: {}", cli.display(), err)),
                raw_log: String::new(),
            }
        }
    };

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    match serde_json::from_str::<serde_json::Value>(stdout.trim()) {
        Ok(value) => {
            if let Some(err) = value.get("error").and_then(|v| v.as_str()) {
                return FetchOutcome {
                    plugin: None,
                    streams: Vec::new(),
                    error: Some(err.to_string()),
                    raw_log: stderr,
                };
            }

            let plugin = value
                .get("plugin")
                .and_then(|v| v.as_str())
                .map(str::to_string);

            let mut streams = Vec::new();
            if let Some(map) = value.get("streams").and_then(|v| v.as_object()) {
                for (name, stream) in map {
                    if name == "best" || name == "worst" {
                        continue;
                    }
                    let protocol = stream
                        .get("type")
                        .and_then(|v| v.as_str())
                        .unwrap_or("stream")
                        .to_string();
                    streams.push(StreamRow {
                        quality: quality_label(name),
                        bitrate: stream
                            .get("bitrate")
                            .and_then(|v| v.as_str())
                            .unwrap_or("—")
                            .to_string(),
                        name: name.clone(),
                        protocol,
                        note: if name == "source" {
                            "best".into()
                        } else {
                            String::new()
                        },
                        best: name == "source",
                    });
                }
            }
            streams.sort_by(|a, b| b.best.cmp(&a.best).then(a.name.cmp(&b.name)));

            FetchOutcome {
                plugin,
                streams,
                error: None,
                raw_log: stderr,
            }
        }
        Err(_) => {
            let mut error = None;
            for line in stderr.lines().rev() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                error = Some(trimmed.trim_start_matches("[cli]").trim().to_string());
                break;
            }
            FetchOutcome {
                plugin: None,
                streams: Vec::new(),
                error: Some(error.unwrap_or_else(|| {
                    if output.status.success() {
                        "The CLI returned no stream data".to_string()
                    } else {
                        format!("The CLI exited with {}", output.status)
                    }
                })),
                raw_log: stderr,
            }
        }
    }
}

fn quality_label(name: &str) -> String {
    let lower = name.to_lowercase();
    if lower.chars().all(|c| c.is_ascii_digit()) {
        format!("{}p", lower)
    } else {
        name.replace('_', " ")
    }
}

/// Build the argument list for starting playback or recording.
fn output_args(settings: &Settings) -> Vec<String> {
    let mut args = Vec::new();
    match settings.output_mode {
        OutputMode::Player => {
            if !settings.passthrough {
                args.push("--player".to_string());
                args.push(settings.player.clone());
                if !settings.player_args.trim().is_empty() {
                    args.push("--player-args".to_string());
                    args.push(settings.player_args.clone());
                }
            } else {
                args.push("--player-passthrough".to_string());
                args.push("hls,http,rtmp".to_string());
            }
        }
        OutputMode::File => {
            args.push("--output".to_string());
            args.push(settings.output_path.clone());
            args.push("--force".to_string());
        }
        OutputMode::Stdout => {
            args.push("--stdout".to_string());
        }
    }
    if settings.retry_open != 3 {
        args.push("--retry-open".to_string());
        args.push(settings.retry_open.to_string());
    }
    if settings.subprocess_errorlog {
        args.push("--subprocess-errorlog".to_string());
    }
    args
}

/// Start playback (or recording) detached from the interface.
pub fn play(cli: &Cli, url: &str, stream: &str, settings: &Settings) -> Result<String, String> {
    let mut args: Vec<String> = Vec::new();
    common_args(&mut args, settings);
    args.extend(output_args(settings));
    args.push(url.to_string());
    args.push(stream.to_string());

    let mut cmd = cli.command();
    cmd.args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    match cmd.spawn() {
        Ok(child) => Ok(format!("{} (pid {})", cli.display(), child.id())),
        Err(err) => Err(format!("Could not start the CLI: {}", err)),
    }
}

/// Resolve a stream to a direct URL, used by the "copy link" action.
pub fn stream_url(
    cli: &Cli,
    url: &str,
    stream: &str,
    settings: &Settings,
) -> Result<String, String> {
    let mut args: Vec<String> = Vec::new();
    common_args(&mut args, settings);
    args.push("--stream-url".to_string());
    args.push(url.to_string());
    args.push(stream.to_string());

    let output = cli
        .command()
        .args(&args)
        .output()
        .map_err(|err| format!("Could not run the CLI: {}", err))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(stderr
            .lines()
            .find(|line| line.contains("error"))
            .unwrap_or("The stream could not be resolved")
            .trim()
            .to_string());
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scripted(script: &str) -> Cli {
        Cli {
            program: "sh".to_string(),
            prefix: vec!["-c".to_string(), script.to_string()],
            python_path: None,
        }
    }

    #[test]
    fn parses_streams_from_cli_json() {
        let cli = scripted(
            r#"echo '{"plugin":"twitch","streams":{"source":{"type":"hls"},"720p":{"type":"hls"}}}'"#,
        );
        let outcome = fetch(&cli, "twitch.tv/day9tv", &Settings::default());

        assert!(outcome.error.is_none());
        assert_eq!(outcome.plugin.as_deref(), Some("twitch"));
        assert_eq!(outcome.streams.len(), 2);
        // The best stream is listed first in the interface.
        assert_eq!(outcome.streams[0].name, "source");
        assert!(outcome.streams[0].best);
        assert_eq!(outcome.streams[1].name, "720p");
    }

    #[test]
    fn surfaces_cli_error_objects() {
        let cli = scripted(r#"echo '{"error":"No plugin can handle URL"}'"#);
        let outcome = fetch(&cli, "invalid.invalid", &Settings::default());

        assert_eq!(outcome.error.as_deref(), Some("No plugin can handle URL"));
        assert!(outcome.streams.is_empty());
    }

    #[test]
    fn labels_quality_names() {
        assert_eq!(quality_label("720"), "720p");
        assert_eq!(quality_label("audio_only"), "audio only");
    }
}
