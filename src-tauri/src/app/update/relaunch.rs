use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use super::{
    model::{is_at_least_version, now_millis},
    store::write_bytes,
};

const MARKER_DIRECTORY: &str = "Prelay";
const MARKER_FILE: &str = "client-update-relaunch.json";
const MAX_AGE_MS: i64 = 10 * 60 * 1000;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct RelaunchMarker {
    version: String,
    requested_at: i64,
}

pub(crate) fn marker_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(MARKER_DIRECTORY).join(MARKER_FILE)
}

pub(crate) fn write(app_data_dir: &Path, version: &str) -> io::Result<()> {
    write_marker(
        app_data_dir,
        &RelaunchMarker {
            version: version.to_string(),
            requested_at: now_millis(),
        },
    )
}

pub(crate) fn consume(app_data_dir: &Path, current_version: &str) -> bool {
    let path = marker_path(app_data_dir);
    let contents = fs::read_to_string(&path).ok();
    let _ = fs::remove_file(&path);
    let Some(contents) = contents else {
        return false;
    };
    let Ok(marker) = serde_json::from_str::<RelaunchMarker>(&contents) else {
        return false;
    };
    let now = now_millis();
    let fresh = marker.requested_at > 0
        && marker.requested_at <= now
        && now.saturating_sub(marker.requested_at) <= MAX_AGE_MS;
    fresh && is_at_least_version(current_version, &marker.version)
}

pub(crate) fn clear(app_data_dir: &Path) -> io::Result<()> {
    match fs::remove_file(marker_path(app_data_dir)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn write_marker(app_data_dir: &Path, marker: &RelaunchMarker) -> io::Result<()> {
    let contents = serde_json::to_vec(marker)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    write_bytes(&marker_path(app_data_dir), &contents)
}

#[cfg(test)]
pub(super) fn write_at(app_data_dir: &Path, version: &str, requested_at: i64) -> io::Result<()> {
    write_marker(
        app_data_dir,
        &RelaunchMarker {
            version: version.to_string(),
            requested_at,
        },
    )
}
