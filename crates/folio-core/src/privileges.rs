//! Who is running Folio (specs/03-workspace.md, "Ao iniciar o app").

/// Whether the process runs with the privileges of root. Folio has no use for
/// them: started with `sudo` it would leave files of root in the user's home
/// and render untrusted documents as root.
pub fn is_root_user() -> bool {
    rustix::process::geteuid().is_root()
}
