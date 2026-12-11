use super::{ProductionManifest, required_ms};
use anyhow::{Result, anyhow, bail};
use std::collections::HashMap;

pub(super) fn validate_timeline(manifest: &ProductionManifest) -> Result<u64> {
    let mut expected = 0u64;
    let mut scene_durations = HashMap::new();
    for scene in &manifest.scenes {
        let duration = required_ms(
            scene.duration_seconds,
            &format!("scene {} duration", scene.id),
        )?;
        if duration == 0 {
            bail!("scene {} duration must be positive", scene.id);
        }
        scene_durations.insert(scene.id.as_str(), duration);
    }
    let mut shot_by_scene: HashMap<&str, u64> = HashMap::new();
    for shot in &manifest.shots {
        let start = required_ms(shot.start_seconds, &format!("shot {} start", shot.id))?;
        let duration = required_ms(shot.duration_seconds, &format!("shot {} duration", shot.id))?;
        if duration == 0 {
            bail!("shot {} duration must be positive", shot.id);
        }
        if start != expected {
            bail!(
                "shot {} starts at {}ms, expected {}ms; run `reel migrate --normalize-timing` or reconform",
                shot.id,
                start,
                expected
            );
        }
        expected = expected
            .checked_add(duration)
            .ok_or_else(|| anyhow!("production timeline duration exceeds supported range"))?;
        let scene_total = shot_by_scene.entry(&shot.scene_id).or_default();
        *scene_total = scene_total
            .checked_add(duration)
            .ok_or_else(|| anyhow!("scene {} duration exceeds supported range", shot.scene_id))?;
    }
    for scene in &manifest.scenes {
        let actual = shot_by_scene.get(scene.id.as_str()).copied().unwrap_or(0);
        if actual != scene_durations[scene.id.as_str()] {
            bail!(
                "scene {} is {}ms but its shots total {}ms",
                scene.id,
                scene_durations[scene.id.as_str()],
                actual
            );
        }
    }
    for platform in &manifest.platforms {
        if required_ms(
            platform.target_duration_seconds,
            &format!("platform {} target duration", platform.name),
        )? != expected
        {
            bail!(
                "platform {} duration does not match timeline",
                platform.name
            );
        }
    }
    for export in &manifest.exports {
        if required_ms(
            export.duration_seconds,
            &format!("export {} duration", export.id),
        )? != expected
        {
            bail!("export {} duration does not match timeline", export.id);
        }
    }
    Ok(expected)
}
