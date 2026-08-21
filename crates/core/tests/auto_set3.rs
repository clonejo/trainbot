use anyhow::Result;
use testdata::{assert_ffmpeg_available, assert_image_snapshot, testdata_path};
use trainbot_core::{AutoStitcher, Config, FitMethod};

use vid::{FileSrc, FrameSource};

#[test]
fn test_masked_stitch() -> Result<()> {
    assert_ffmpeg_available();
    let mask = imutil::load(testdata_path("set3/masked-mask.png"))
        .unwrap()
        .into_rgba8();

    let config = Config {
        // Original masked.mp4 is scaled down by 0.8 to save space.
        pixels_per_m: 111.0 * 0.8,
        min_speed_kph: 1.0,
        max_speed_kph: 70.0,
        min_length_m: 10.0,
        max_frame_count_per_seq: 1500,
        mask: Some(mask),
        video_encoder: trainbot_core::VideoEncoder::Libx264,
    };

    let name = "set3/masked.mp4";
    let path = testdata_path(name);
    let reference_path = testdata_path("set3/masked.png");
    let mut src = FileSrc::open(&path).unwrap_or_else(|e| panic!("open {name}: {e}"));
    let mut stitcher = AutoStitcher::new(config, FitMethod::Ransac);

    let train = loop {
        match src.next_frame() {
            Ok(Some(frame)) => {
                if let Ok(Some(train)) = stitcher.frame(frame) {
                    break train;
                }
            }
            // end of src:
            Ok(None) => {
                break stitcher
                    .try_stitch_and_reset()
                    .unwrap()
                    .unwrap_or_else(|| panic!("{name}: no train found"));
            }
            Err(e) => panic!("{name}: frame error: {e}"),
        }
    };

    assert_image_snapshot(&reference_path, &train.image)?;

    Ok(())
}
