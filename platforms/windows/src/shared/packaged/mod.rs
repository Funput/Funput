//! Whether this process is running as an MSIX / Store package.
//!
//! A packaged install lives under `WindowsApps` (read-only). The portable
//! `.exe` must keep writing next to itself, swapping updates, and using
//! `HKCU\…\Run`; those all fail or violate Store policy when packaged.
//! [`startup_task`] is the packaged replacement for that Run key.

pub mod startup_task;

/// First call (null buffer) when a package identity exists.
const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
const ERROR_SUCCESS: u32 = 0;

/// True when Windows reports a package identity for this process.
pub fn is_packaged() -> bool {
    packaged_from_status(probe_status())
}

/// Interprets the status of `GetCurrentPackageFullName`'s length probe.
///
/// Packaged: `ERROR_SUCCESS` or `ERROR_INSUFFICIENT_BUFFER`. Unpackaged: any other
/// code, `APPMODEL_ERROR_NO_PACKAGE` as well as a surprising failure, which must not
/// disable portable update/autostart.
pub fn packaged_from_status(status: u32) -> bool {
    matches!(status, ERROR_SUCCESS | ERROR_INSUFFICIENT_BUFFER)
}

fn probe_status() -> u32 {
    use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;

    let mut len = 0u32;
    unsafe { GetCurrentPackageFullName(&raw mut len, None) }.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `GetCurrentPackageFullName` when this process has no package identity.
    const APPMODEL_ERROR_NO_PACKAGE: u32 = 15700;

    #[test]
    fn insufficient_buffer_means_packaged() {
        assert!(packaged_from_status(ERROR_INSUFFICIENT_BUFFER));
    }

    #[test]
    fn success_means_packaged() {
        assert!(packaged_from_status(ERROR_SUCCESS));
    }

    #[test]
    fn no_package_means_portable() {
        assert!(!packaged_from_status(APPMODEL_ERROR_NO_PACKAGE));
    }

    #[test]
    fn unknown_status_stays_portable() {
        assert!(!packaged_from_status(5));
        assert!(!packaged_from_status(u32::MAX));
    }
}
