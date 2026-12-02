use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use atomic_write_file::AtomicWriteFile;
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

pub trait RelaySettingsStore: Send + Sync {
    fn load(&self) -> Result<Option<String>, String>;
    fn save(&self, relay_url: &str) -> Result<(), String>;
}

/// 服务地址变更的进程级广播。
///
/// 保存真实地址变化或连接成功后递增版本；每个消费者持有自己的 receiver，
/// 不会因为等待者数量变化而丢失通知。
#[derive(Clone, Debug)]
pub(crate) struct RelaySettingsRevision {
    version: watch::Sender<u64>,
}

impl Default for RelaySettingsRevision {
    fn default() -> Self {
        Self {
            version: watch::channel(0).0,
        }
    }
}

impl RelaySettingsRevision {
    pub(crate) fn bump(&self) {
        self.version
            .send_modify(|version| *version = version.wrapping_add(1));
    }

    pub(crate) fn subscribe(&self) -> watch::Receiver<u64> {
        self.version.subscribe()
    }
}

#[derive(Clone, Debug)]
pub struct FileRelaySettingsStore {
    path: PathBuf,
}

#[derive(Debug, Deserialize, Serialize)]
struct RelaySettingsRecord {
    relay_url: String,
}

impl FileRelaySettingsStore {
    pub fn at(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    fn ensure_parent_dir(&self) -> Result<(), String> {
        let parent = self
            .path
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent).map_err(store_error)
    }
}

impl RelaySettingsStore for FileRelaySettingsStore {
    fn load(&self) -> Result<Option<String>, String> {
        match fs::read_to_string(&self.path) {
            Ok(contents) => {
                let record = serde_json::from_str::<RelaySettingsRecord>(&contents)
                    .map_err(|_| "relay settings are not valid JSON".to_owned())?;
                (!record.relay_url.trim().is_empty())
                    .then_some(record.relay_url)
                    .ok_or_else(|| "relay settings URL is empty".to_owned())
                    .map(Some)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(store_error(error)),
        }
    }

    fn save(&self, relay_url: &str) -> Result<(), String> {
        if relay_url.trim().is_empty() {
            return Err("relay settings URL is empty".to_owned());
        }
        self.ensure_parent_dir()?;
        let contents = serde_json::to_vec(&RelaySettingsRecord {
            relay_url: relay_url.to_owned(),
        })
        .map_err(|_| "relay settings cannot be serialized".to_owned())?;
        let mut file = AtomicWriteFile::open(&self.path).map_err(store_error)?;
        file.write_all(&contents).map_err(store_error)?;
        file.sync_all().map_err(store_error)?;
        file.commit().map_err(store_error)
    }
}

fn store_error(error: std::io::Error) -> String {
    format!("relay settings file operation failed: {error}")
}

#[cfg(test)]
mod tests {
    use super::RelaySettingsRevision;

    #[test]
    fn revision_wakes_every_subscriber() {
        tauri::async_runtime::block_on(async {
            let revision = RelaySettingsRevision::default();
            let mut first = revision.subscribe();
            let mut second = revision.subscribe();

            revision.bump();

            tokio::time::timeout(std::time::Duration::from_secs(1), async {
                first.changed().await.expect("first subscriber");
                second.changed().await.expect("second subscriber");
            })
            .await
            .expect("both subscribers observe the revision");
        });
    }
}
