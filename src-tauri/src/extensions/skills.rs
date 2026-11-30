use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

use prelay_protocol::ExtensionFile;

use crate::relay::client::ClientError;

use super::{
    atomic_write, decode_extension_file,
    host_state::{
        hash_bytes, normalize_path, ArtifactHealth, HostState, PluginArtifact, SkillFileHash,
    },
    ownership::{self, Owner},
    storage_error, SKILLS_PREFIX,
};

#[derive(Clone, Debug)]
pub(crate) struct ManagedSkillRoot {
    pub package: String,
    pub version: String,
}

struct SkillInstallContents<'a> {
    files: Vec<(&'a ExtensionFile, Vec<u8>)>,
    roots: BTreeSet<String>,
    removed_roots: BTreeSet<String>,
}

pub(crate) struct SkillInstall {
    pub names: Vec<String>,
    pub files: Vec<SkillFileHash>,
}

pub(crate) fn preflight_skill_files(
    target_root: &Path,
    package: &str,
    files: &[ExtensionFile],
    overwrite: bool,
    state: &HostState,
) -> Result<SkillInstall, ClientError> {
    let contents = skill_install_contents(files)?;
    ensure_available(target_root, package, &contents.roots, overwrite, state)?;
    ensure_unmodified(target_root, package, &contents.roots, overwrite, state)?;
    Ok(skill_install_plan(&contents))
}

pub(super) fn install_skill_files(
    target_root: &Path,
    package: &str,
    files: &[ExtensionFile],
    overwrite: bool,
    state: &HostState,
) -> Result<SkillInstall, ClientError> {
    if package.is_empty() {
        return Err(ClientError::new(
            "invalid_response",
            "skill package name is empty",
        ));
    }
    let contents = skill_install_contents(files)?;
    ensure_available(target_root, package, &contents.roots, overwrite, state)?;
    ensure_unmodified(target_root, package, &contents.roots, overwrite, state)?;
    let staging = skill_staging_root(target_root)?;
    let staged = (|| {
        for (source, content) in &contents.files {
            let relative = source
                .path
                .strip_prefix(SKILLS_PREFIX)
                .expect("validated skill path");
            atomic_write(&staging.join(relative), content)?;
        }
        for root in &contents.roots {
            replace_skill_root(target_root, root, &staging.join(root))?;
        }
        Ok(())
    })();
    let _ = fs::remove_dir_all(&staging);
    staged?;
    for root in &contents.removed_roots {
        let path = target_root.join(root);
        if path.exists() {
            fs::remove_dir_all(&path).map_err(storage_error)?;
        }
    }
    Ok(skill_install_plan(&contents))
}

fn skill_install_plan(contents: &SkillInstallContents<'_>) -> SkillInstall {
    let files = contents
        .files
        .iter()
        .map(|(source, content)| {
            let relative = source
                .path
                .strip_prefix(SKILLS_PREFIX)
                .expect("validated skill path");
            SkillFileHash {
                path: relative.to_string(),
                hash: hash_bytes(content),
            }
        })
        .collect();
    SkillInstall {
        names: contents.roots.iter().cloned().collect(),
        files,
    }
}

fn skill_staging_root(target_root: &Path) -> Result<std::path::PathBuf, ClientError> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let parent = target_root.parent().ok_or_else(|| {
        ClientError::new(
            "local_extensions_error",
            "技能目标缺少父目录，无法安全写入。",
        )
    })?;
    Ok(parent.join(format!(
        ".prelay-skill-staging-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )))
}

fn replace_skill_root(target_root: &Path, root: &str, staged: &Path) -> Result<(), ClientError> {
    fs::create_dir_all(target_root).map_err(storage_error)?;
    let target = target_root.join(root);
    let backup = if target.exists() {
        let backup = target_root.join(format!(
            ".prelay-skill-backup-{}-{}",
            std::process::id(),
            root
        ));
        fs::rename(&target, &backup).map_err(storage_error)?;
        Some(backup)
    } else {
        None
    };
    match fs::rename(staged, &target) {
        Ok(()) => {
            if let Some(backup) = backup {
                remove_path(&backup)?;
            }
            Ok(())
        }
        Err(error) => {
            if let Some(backup) = backup {
                let _ = fs::rename(backup, &target);
            }
            Err(storage_error(error))
        }
    }
}

fn remove_path(path: &Path) -> Result<(), ClientError> {
    if !path.exists() {
        return Ok(());
    }
    fs::remove_dir_all(path)
        .or_else(|_| fs::remove_file(path))
        .map_err(storage_error)
}

pub(crate) fn remove_skill_roots(target_root: &Path, names: &[String]) -> Result<(), ClientError> {
    for name in names {
        let Some(root) = safe_skill_root(name) else {
            return Err(ClientError::new(
                "local_extensions_error",
                "已安装 Skill 状态包含无效目录。",
            ));
        };
        let path = target_root.join(root);
        if path.exists() {
            fs::remove_dir_all(&path).map_err(storage_error)?;
        }
    }
    Ok(())
}

pub(crate) fn health(
    target_root: &Path,
    names: &[String],
    files: &[SkillFileHash],
) -> ArtifactHealth {
    if names.is_empty() {
        return ArtifactHealth::Missing;
    }
    if !names
        .iter()
        .all(|name| safe_skill_root(name).is_some_and(|root| target_root.join(root).is_dir()))
    {
        ArtifactHealth::Missing
    } else if files.is_empty() {
        // 旧状态没有文件摘要，只能确认目录存在。
        ArtifactHealth::Managed
    } else {
        for file in files {
            match fs::read(target_root.join(&file.path)) {
                Ok(content) if hash_bytes(&content) == file.hash => {}
                Ok(_) => return ArtifactHealth::Modified,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return ArtifactHealth::Missing;
                }
                Err(_) => return ArtifactHealth::Missing,
            }
        }
        ArtifactHealth::Managed
    }
}

pub(crate) fn managed_skill_roots(
    state: &HostState,
    target_root: &Path,
) -> BTreeMap<String, ManagedSkillRoot> {
    let target = normalize_path(target_root);
    let mut roots = BTreeMap::new();
    for plugin in state.active_plugins() {
        for artifact in &plugin.artifacts {
            let PluginArtifact::Skill {
                target: artifact_target,
                names,
                ..
            } = artifact
            else {
                continue;
            };
            if artifact_target != &target {
                continue;
            }
            for name in names {
                roots.insert(
                    name.clone(),
                    ManagedSkillRoot {
                        package: plugin.name.clone(),
                        version: plugin.version.clone(),
                    },
                );
            }
        }
    }
    roots
}

fn ensure_available(
    target_root: &Path,
    package: &str,
    roots: &BTreeSet<String>,
    overwrite: bool,
    state: &HostState,
) -> Result<(), ClientError> {
    for root in roots {
        match ownership::skill_owner(state, package, target_root, root) {
            Owner::Owned => {}
            Owner::Other(name) => return Err(ownership::owned_elsewhere(name)),
            Owner::None => {
                if !overwrite && target_root.join(root).exists() {
                    return Err(ownership::unmanaged_exists());
                }
            }
        }
    }
    Ok(())
}

fn ensure_unmodified(
    target_root: &Path,
    package: &str,
    roots: &BTreeSet<String>,
    overwrite: bool,
    state: &HostState,
) -> Result<(), ClientError> {
    if overwrite {
        return Ok(());
    }
    let target = normalize_path(target_root);
    let previous = state
        .plugin(package)
        .into_iter()
        .flat_map(|plugin| plugin.artifacts.iter())
        .find_map(|artifact| match artifact {
            PluginArtifact::Skill {
                target: artifact_target,
                files,
                ..
            } if artifact_target == &target => Some(files.as_slice()),
            _ => None,
        })
        .unwrap_or(&[]);
    if previous.is_empty() {
        return Ok(());
    }
    for root in roots {
        if skill_root_modified(target_root, root, previous)? {
            return Err(ClientError::new(
                "extension_target_exists",
                "技能目录包含本机修改，确认后可覆盖安装。",
            ));
        }
    }
    Ok(())
}

fn skill_root_modified(
    target_root: &Path,
    root: &str,
    previous: &[SkillFileHash],
) -> Result<bool, ClientError> {
    let prefix = format!("{root}/");
    let expected = previous
        .iter()
        .filter(|file| file.path.starts_with(&prefix))
        .map(|file| (file.path.clone(), file.hash.clone()))
        .collect::<BTreeMap<_, _>>();
    if expected.is_empty() {
        return Ok(false);
    }
    let target = target_root.join(root);
    if !target.exists() {
        return Ok(false);
    }
    if target
        .symlink_metadata()
        .map_err(storage_error)?
        .file_type()
        .is_symlink()
        || !target.is_dir()
    {
        return Ok(true);
    }
    walk_skill_root(target_root, &target, &expected)
}

fn walk_skill_root(
    target_root: &Path,
    current: &Path,
    expected: &BTreeMap<String, String>,
) -> Result<bool, ClientError> {
    for entry in fs::read_dir(current).map_err(storage_error)? {
        let entry = entry.map_err(storage_error)?;
        let file_type = entry.file_type().map_err(storage_error)?;
        if file_type.is_symlink() {
            return Ok(true);
        }
        let path = entry.path();
        if file_type.is_dir() {
            if walk_skill_root(target_root, &path, expected)? {
                return Ok(true);
            }
            continue;
        }
        let relative = path
            .strip_prefix(target_root)
            .map_err(|_| ClientError::new("local_extensions_error", "技能目录路径无法解析。"))?;
        let key = relative.to_string_lossy().replace('\\', "/");
        let Some(hash) = expected.get(&key) else {
            return Ok(true);
        };
        if hash_bytes(&fs::read(&path).map_err(storage_error)?) != *hash {
            return Ok(true);
        }
    }
    Ok(false)
}

fn skill_install_contents(
    files: &[ExtensionFile],
) -> Result<SkillInstallContents<'_>, ClientError> {
    let mut contents = SkillInstallContents {
        files: Vec::new(),
        roots: BTreeSet::new(),
        removed_roots: BTreeSet::new(),
    };
    for source in files {
        let relative = source.path.strip_prefix(SKILLS_PREFIX).ok_or_else(|| {
            ClientError::new("invalid_response", "skill install bundle is invalid")
        })?;
        let mut parts = relative.split('/');
        let root = parts
            .next()
            .filter(|part| !part.is_empty())
            .ok_or_else(|| {
                ClientError::new("invalid_response", "skill install bundle is invalid")
            })?;
        let remaining = parts.collect::<Vec<_>>();
        if let Some(removed_root) = root.strip_prefix('.') {
            if removed_root.is_empty() || remaining.as_slice() != [".gitkeep"] {
                return Err(ClientError::new(
                    "invalid_response",
                    "skill delete marker is invalid",
                ));
            }
            contents.removed_roots.insert(removed_root.to_string());
            continue;
        }
        contents.roots.insert(root.to_string());
        contents
            .files
            .push((source, decode_extension_file(source)?));
    }
    Ok(contents)
}

fn safe_skill_root(root: &str) -> Option<&str> {
    (!root.is_empty() && !matches!(root, "." | "..") && !root.contains(['/', '\\'])).then_some(root)
}
