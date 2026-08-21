use std::str::FromStr as _;

use anyhow::{Context as _, Result};
use camino::{Utf8Path, Utf8PathBuf};
use image::DynamicImage;

pub fn testdata_path(name: &str) -> Utf8PathBuf {
    Utf8PathBuf::from_str(env!("CARGO_MANIFEST_DIR"))
        .unwrap()
        .join("../../internal/pkg/stitch/testdata")
        .join(name)
}

pub fn assert_ffmpeg_available() {
    let ffmpeg_available = std::process::Command::new("ffprobe")
        .arg("-version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if !ffmpeg_available {
        panic!("ffprobe not found");
    }
}

pub fn assert_near(got: f64, want: f64, tol: f64, label: &str) {
    assert!(
        (got - want).abs() <= tol,
        "{label}: got {got:.3}, want {want:.3} ± {tol}"
    );
}

/// Compare a freshly generated image against a stored snapshot.
pub fn assert_image_snapshot(
    reference_path: &Utf8Path,
    generated: &image::RgbaImage,
) -> Result<()> {
    let generated_path = reference_path.with_extension("generated.png");
    imutil::save(
        &generated_path,
        &DynamicImage::ImageRgba8(generated.clone()),
    )
    .with_context(|| format!("save png {generated_path}"))?;

    let reference = image::open(reference_path)
        .with_context(|| format!("opening snapshot at {reference_path}"))?
        .into_rgba8();

    let result = image_compare::rgba_hybrid_compare(&reference, generated)
        .expect("images had different dimensions");

    const THRESHOLD: f64 = 0.98; // tune per test; 1.0 == identical

    if result.score < THRESHOLD {
        // Dump a diff image so you can see what changed.
        let diff_path = reference_path.with_extension("diff.png");
        result.image.to_color_map().save(&diff_path).ok();
        panic!(
            "image '{}' diverged: score {:.4} < {THRESHOLD} (diff at {diff_path})",
            reference_path.file_name().unwrap(),
            result.score
        );
    }
    Ok(())
}
