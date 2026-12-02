//! The sources of an import, as paths the core can read (specs/09-entrada.md,
//! "Importação"). Android's file picker hands `content://` URIs instead: each
//! one is copied, under its own name, to a temporary folder in the app cache,
//! which goes away with the import. Other platforms pass the paths as they are.

use std::path::PathBuf;

/// Paths for the core, and how many sources could not become one
/// (the provider did not let the Folio read them, or gave them no name).
pub struct Staged {
    pub sources: Vec<PathBuf>,
    pub unreadable: u32,
    /// Holds the copies; dropping it deletes them.
    _dir: Option<tempfile::TempDir>,
}

#[cfg(not(target_os = "android"))]
pub fn stage(_app: &tauri::AppHandle, sources: Vec<PathBuf>) -> std::io::Result<Staged> {
    Ok(Staged {
        sources,
        unreadable: 0,
        _dir: None,
    })
}

#[cfg(target_os = "android")]
pub use android::stage;

#[cfg(target_os = "android")]
mod android {
    use std::fs::{self, File};
    use std::io;
    use std::os::fd::AsRawFd;
    use std::path::{Path, PathBuf};

    use tauri::{AppHandle, Manager};
    use tauri_plugin_fs::{FilePath, FsExt, OpenOptions};

    use super::Staged;

    const SCHEME: &str = "content://";
    const FILE_SCHEME: &str = "file://";

    /// Copies every `content://` source into a fresh folder of the app cache;
    /// a source that does not open or has no name is skipped.
    pub fn stage(app: &AppHandle, sources: Vec<PathBuf>) -> io::Result<Staged> {
        let cache = app.path().app_cache_dir().map_err(io::Error::other)?;
        fs::create_dir_all(&cache)?;
        let dir = tempfile::Builder::new()
            .prefix("import")
            .tempdir_in(cache)?;
        let mut staged = Staged {
            sources: Vec::new(),
            unreadable: 0,
            _dir: None,
        };
        for (index, source) in sources.iter().enumerate() {
            match stage_one(app, source, &dir.path().join(index.to_string())) {
                Some(path) => staged.sources.push(path),
                None => staged.unreadable += 1,
            }
        }
        staged._dir = Some(dir);
        Ok(staged)
    }

    /// A plain path as it is, a `file://` URI as its path, and a
    /// `content://` URI copied into `slot`.
    fn stage_one(app: &AppHandle, source: &Path, slot: &Path) -> Option<PathBuf> {
        let text = source.to_str().unwrap_or_default();
        if text.starts_with(FILE_SCHEME) {
            return text.parse::<FilePath>().ok()?.into_path().ok();
        }
        let Some(uri) = Some(text).filter(|text| text.starts_with(SCHEME)) else {
            return Some(source.to_path_buf());
        };
        copy_uri(app, uri, slot)
            .inspect_err(|error| log::warn!("cannot import {uri}: {error}"))
            .ok()
    }

    fn copy_uri(app: &AppHandle, uri: &str, slot: &Path) -> io::Result<PathBuf> {
        let path: FilePath = uri.parse().map_err(io::Error::other)?;
        let mut file = app.fs().open(path, read_only())?;
        let name = file_name(&file).ok_or_else(|| io::Error::other("the file has no name"))?;
        fs::create_dir_all(slot)?;
        let target = slot.join(name);
        io::copy(&mut file, &mut File::create(&target)?)?;
        Ok(target)
    }

    fn read_only() -> OpenOptions {
        let mut options = OpenOptions::new();
        options.read(true);
        options
    }

    /// The name of the file behind the descriptor the provider opened. A
    /// virtual file (a pipe from a cloud app) has no path, hence no name.
    fn file_name(file: &File) -> Option<String> {
        let target = fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd())).ok()?;
        if !target.is_absolute() {
            return None;
        }
        target.file_name()?.to_str().map(str::to_owned)
    }
}
