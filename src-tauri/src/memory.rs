//! Giving freed memory back to the system (spec 08, "Execução").
//!
//! glibc keeps what a conversion frees inside its arenas, so the app stayed
//! at ~400 MB after converting a 13 MB PDF while only ~60 MB were in use
//! (hurdle.md, "A RAM do app não volta depois de uma conversão"). Other
//! platforms' allocators are left alone: these are no-ops there.

/// Allocations above this size get their own mapping, which goes back to
/// the system on free. glibc raises the threshold after each such free (up
/// to 32 MiB), and the large buffers of a conversion then land in the
/// arenas and fragment them; fixing it turns that adjustment off.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
const MMAP_THRESHOLD: libc::c_int = 128 * 1024;

/// Fixes glibc's mmap threshold. Call once, at startup.
pub fn tune_allocator() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    if !glibc::set_mmap_threshold(MMAP_THRESHOLD) {
        log::warn!("cannot fix the malloc mmap threshold");
    }
}

/// Returns the free pages of every arena to the system. Call after a peak,
/// such as the end of a conversion.
pub fn release_free_memory() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    glibc::trim();
}

/// The only unsafe code of the project (AGENTS.md, "Regras de código").
#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[allow(unsafe_code)]
mod glibc {
    pub fn set_mmap_threshold(bytes: libc::c_int) -> bool {
        // SAFETY: mallopt only changes glibc's tuning; any value is accepted
        // or rejected through its return (1 on success).
        unsafe { libc::mallopt(libc::M_MMAP_THRESHOLD, bytes) == 1 }
    }

    pub fn trim() {
        // SAFETY: malloc_trim takes each arena's lock and only returns free
        // pages; it never touches memory in use.
        unsafe { libc::malloc_trim(0) };
    }
}
