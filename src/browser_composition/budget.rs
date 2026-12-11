use anyhow::{Context, Result, bail};

use super::BrowserCompositionManifest;

#[derive(Clone, Copy, Debug)]
pub struct RenderLimits {
    pub max_frames: u64,
    pub max_pixels_per_frame: u64,
    pub max_frame_storage_bytes: u64,
}

impl RenderLimits {
    pub const DEFAULT_MAX_FRAMES: u64 = 18_000;
    pub const DEFAULT_MAX_PIXELS_PER_FRAME: u64 = 3840 * 2160;
    pub const DEFAULT_MAX_FRAME_STORAGE_BYTES: u64 = 16 * 1024 * 1024 * 1024;

    pub(crate) fn admit(
        &self,
        manifest: &BrowserCompositionManifest,
    ) -> Result<FrameStorageBudget> {
        if self.max_frames == 0
            || self.max_pixels_per_frame == 0
            || self.max_frame_storage_bytes == 0
        {
            bail!("browser render limits must be positive");
        }
        if manifest.frame_count > self.max_frames {
            bail!("browser composition exceeds the frame budget; adjust --max-frames");
        }
        let pixels = u64::from(manifest.width) * u64::from(manifest.height);
        if pixels > self.max_pixels_per_frame {
            bail!("browser composition exceeds the pixel budget; adjust --max-pixels-per-frame");
        }
        // Budget RGBA pixels, row filters and conservative PNG encoding overhead.
        let raw_bytes = pixels
            .checked_mul(4)
            .and_then(|bytes| bytes.checked_add(u64::from(manifest.height)))
            .context("browser frame storage estimate overflows")?;
        let frame_bytes = raw_bytes
            .checked_add(raw_bytes / 100)
            .and_then(|bytes| bytes.checked_add(65_536))
            .context("browser frame storage estimate overflows")?;
        let estimated_bytes = frame_bytes
            .checked_mul(manifest.frame_count)
            .context("browser frame storage estimate overflows")?;
        if estimated_bytes > self.max_frame_storage_bytes {
            bail!(
                "browser composition exceeds the estimated frame storage budget; reduce frames or resolution, or adjust --max-frame-storage-bytes"
            );
        }
        Ok(FrameStorageBudget {
            maximum: self.max_frame_storage_bytes,
            written: 0,
        })
    }
}

impl Default for RenderLimits {
    fn default() -> Self {
        Self {
            max_frames: Self::DEFAULT_MAX_FRAMES,
            max_pixels_per_frame: Self::DEFAULT_MAX_PIXELS_PER_FRAME,
            max_frame_storage_bytes: Self::DEFAULT_MAX_FRAME_STORAGE_BYTES,
        }
    }
}

#[derive(Debug)]
pub(crate) struct FrameStorageBudget {
    maximum: u64,
    written: u64,
}

impl FrameStorageBudget {
    pub(crate) fn charge(&mut self, bytes: usize) -> Result<()> {
        let written = self
            .written
            .checked_add(u64::try_from(bytes)?)
            .context("browser captured frame storage overflows")?;
        if written > self.maximum {
            bail!("browser captured frames exceed the frame storage budget");
        }
        self.written = written;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> BrowserCompositionManifest {
        BrowserCompositionManifest {
            schema: super::super::MANIFEST_SCHEMA.into(),
            source: super::super::HashedAsset {
                path: "source.html".into(),
                sha256: "0".repeat(64),
            },
            assets: vec![],
            width: 200,
            height: 100,
            fps: 24,
            frame_count: 2,
            dynamic_regions: vec![],
            audio: None,
            source_clock: None,
            audio_window: None,
            lossless_master: None,
        }
    }

    fn limits() -> RenderLimits {
        RenderLimits {
            max_frames: 2,
            max_pixels_per_frame: 20_000,
            max_frame_storage_bytes: 1_000_000,
        }
    }

    #[test]
    fn frame_and_pixel_limits_accept_boundaries_and_reject_overages() {
        limits().admit(&manifest()).unwrap();
        for (limits, expected) in [
            (
                RenderLimits {
                    max_frames: 1,
                    ..limits()
                },
                "frame budget",
            ),
            (
                RenderLimits {
                    max_pixels_per_frame: 19_999,
                    ..limits()
                },
                "pixel budget",
            ),
        ] {
            assert!(
                limits
                    .admit(&manifest())
                    .unwrap_err()
                    .to_string()
                    .contains(expected)
            );
        }
    }

    #[test]
    fn storage_admission_requires_room_for_the_whole_capture_sequence() {
        let small = RenderLimits {
            max_frame_storage_bytes: 200_000,
            ..limits()
        };
        let mut one_frame = manifest();
        one_frame.frame_count = 1;
        small.admit(&one_frame).unwrap();
        assert!(
            small
                .admit(&manifest())
                .unwrap_err()
                .to_string()
                .contains("estimated frame storage budget")
        );
        limits().admit(&manifest()).unwrap();
    }

    #[test]
    fn zero_limits_cannot_disable_admission() {
        for limits in [
            RenderLimits {
                max_frames: 0,
                ..limits()
            },
            RenderLimits {
                max_pixels_per_frame: 0,
                ..limits()
            },
            RenderLimits {
                max_frame_storage_bytes: 0,
                ..limits()
            },
        ] {
            assert!(
                limits
                    .admit(&manifest())
                    .unwrap_err()
                    .to_string()
                    .contains("positive")
            );
        }
    }

    #[test]
    fn storage_estimates_reject_pixel_and_sequence_overflow() {
        let unlimited = RenderLimits {
            max_frames: u64::MAX,
            max_pixels_per_frame: u64::MAX,
            max_frame_storage_bytes: u64::MAX,
        };
        let mut huge = manifest();
        huge.width = u32::MAX - 1;
        huge.height = u32::MAX - 1;
        assert!(
            unlimited
                .admit(&huge)
                .unwrap_err()
                .to_string()
                .contains("overflows")
        );
        huge = manifest();
        huge.frame_count = u64::MAX;
        assert!(
            unlimited
                .admit(&huge)
                .unwrap_err()
                .to_string()
                .contains("overflows")
        );
    }

    #[test]
    fn captured_bytes_are_bounded_before_writing_and_failed_charges_do_not_advance() {
        let mut budget = FrameStorageBudget {
            maximum: 8,
            written: 0,
        };
        budget.charge(5).unwrap();
        budget.charge(3).unwrap();
        assert!(budget.charge(1).is_err());
        assert_eq!(budget.written, 8);
        let mut overflow = FrameStorageBudget {
            maximum: u64::MAX,
            written: u64::MAX,
        };
        assert!(overflow.charge(1).is_err());
        assert_eq!(overflow.written, u64::MAX);
    }
}
