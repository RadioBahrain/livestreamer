//! Render the interface to PNG files without a display server.
//!
//! The images are written deterministically, so this command always
//! reproduces the screenshots committed under `docs/_static`:
//!
//! ```console
//! cargo run --manifest-path gui/Cargo.toml --no-default-features \
//!     --bin screenshot -- docs/_static
//! ```
//!
//! Pass `--check` to only verify that the committed files still match:
//!
//! ```console
//! cargo run --manifest-path gui/Cargo.toml --no-default-features \
//!     --bin screenshot -- --check docs/_static
//! ```

use std::path::PathBuf;
use std::process::ExitCode;

use livestreamer_studio::shots;

fn main() -> ExitCode {
    let mut out_dir = None;
    let mut check_only = false;

    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--check" => check_only = true,
            "-h" | "--help" => {
                println!("usage: screenshot [--check] [OUTPUT_DIR]");
                return ExitCode::SUCCESS;
            }
            other => out_dir = Some(PathBuf::from(other)),
        }
    }

    let out_dir = out_dir.unwrap_or_else(|| PathBuf::from("docs/_static"));

    if check_only {
        return match shots::check(&out_dir) {
            Ok(()) => {
                println!("screenshots in {} are up to date", out_dir.display());
                ExitCode::SUCCESS
            }
            Err(problems) => {
                eprintln!("screenshots in {} are out of date:", out_dir.display());
                for problem in problems {
                    eprintln!("  {problem}");
                }
                eprintln!(
                    "regenerate them with: cargo run --no-default-features --bin screenshot -- {}",
                    out_dir.display()
                );
                ExitCode::FAILURE
            }
        };
    }

    match shots::write_all(&out_dir) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("could not write screenshots: {error}");
            ExitCode::FAILURE
        }
    }
}
