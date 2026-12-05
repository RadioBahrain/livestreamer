//! The screenshots committed under `docs/_static` must be exactly what the
//! screenshot binary produces, so the documented regeneration command can be
//! trusted and CI notices any drift.

#[test]
fn committed_screenshots_match_the_renderer() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/_static");

    if let Err(problems) = livestreamer_studio::shots::check(&dir) {
        panic!(
            "committed screenshots in {} do not match the renderer:\n{}\n\
             regenerate them with:\n    \
             cargo run --no-default-features --bin screenshot -- docs/_static",
            dir.display(),
            problems.join("\n")
        );
    }
}
