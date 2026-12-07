//! The directory pre-selected on first run (spec 03).

use std::path::{Path, PathBuf};

/// `Folio/` inside the system documents dir (`XDG_DOCUMENTS_DIR`, which
/// follows the system language), or `~/Documents/Folio` without it.
pub fn default_workspace_dir(documents_dir: Option<&Path>, home: &Path) -> PathBuf {
    let documents = documents_dir.map_or_else(|| home.join("Documents"), Path::to_path_buf);
    documents.join("Folio")
}

/// Android (spec 03, "Workspace no Android"): `Folio/` in the public
/// Documents, which the system only gives with all-files access, and in the
/// app's private documents dir otherwise.
pub fn android_workspace_dir(public_documents: Option<&Path>, private_documents: &Path) -> PathBuf {
    public_documents.unwrap_or(private_documents).join("Folio")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_workspace_dir_is_folio_inside_documents_dir() {
        let dir = default_workspace_dir(
            Some(Path::new("/home/caio/Documentos")),
            Path::new("/home/caio"),
        );

        assert_eq!(dir, Path::new("/home/caio/Documentos/Folio"));
    }

    #[test]
    fn default_workspace_dir_falls_back_to_home_documents() {
        let dir = default_workspace_dir(None, Path::new("/home/caio"));

        assert_eq!(dir, Path::new("/home/caio/Documents/Folio"));
    }

    #[test]
    fn default_workspace_dir_is_public_documents_when_access_is_granted() {
        let dir = android_workspace_dir(
            Some(Path::new("/storage/emulated/0/Documents")),
            Path::new("/storage/emulated/0/Android/data/app.folio.document/files/Documents"),
        );

        assert_eq!(dir, Path::new("/storage/emulated/0/Documents/Folio"));
    }

    #[test]
    fn default_workspace_dir_stays_private_without_access() {
        let private =
            Path::new("/storage/emulated/0/Android/data/app.folio.document/files/Documents");

        let dir = android_workspace_dir(None, private);

        assert_eq!(dir, private.join("Folio"));
    }
}
