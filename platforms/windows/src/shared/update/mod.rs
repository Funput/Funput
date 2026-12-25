//! Auto-update, mirroring the macOS Sparkle setup as closely as Windows allows.
//!
//! The release pipeline publishes a small JSON manifest (`funput-windows.json`)
//! next to the `.exe` on the GitHub Release, signed with the **same Ed25519 key
//! Sparkle uses for macOS**. We fetch the manifest from a fixed
//! `releases/latest/download/…` URL (a redirect to the asset, not the REST API,
//! so there is no rate limit), compare versions, then, if newer, download the
//! new `.exe`, verify its signature against the embedded public key, swap the
//! running executable in place, and relaunch.
//!
//! Checks are manual-only (parity with macOS `SUEnableAutomaticChecks=false`):
//! nothing here runs unless the user clicks "Kiểm tra".
//!
//! Because Funput on Windows is just a tray process (not a system-loaded input
//! method like on macOS), the relaunch needs no log-out: we spawn the new
//! binary and exit. And since our own process writes the new file, it carries no
//! Mark-of-the-Web, so the relaunch does not trip SmartScreen.
//!
//! # Layout
//!
//! - `feed`: fetching the manifest and the new `.exe` over the network.
//! - `install`: verifying the signature, swapping the binary, relaunching.
//! - `leftovers`: the new build deleting the old one once nothing runs from it.
//! - `progress`: telling how far a download has come.
//!
//! The version comparison and the shared types stay here, since both halves and
//! the Funput page need them.

mod feed;
mod install;
mod leftovers;
mod progress;

use serde::Deserialize;

pub use feed::{download, fetch_manifest};
pub use install::{relaunch, stage_and_replace, verify};
pub use leftovers::remove_leftovers;

/// Ed25519 public key used to verify update signatures. This MUST stay identical
/// to `SUPublicEDKey` in the macOS `Info.plist`: both platforms are signed with
/// the one `SPARKLE_ED_PRIVATE_KEY` secret in CI.
const PUBLIC_ED_KEY: &str = "wDWk569Lmn9WmjPn1ZwHMTp/KW+nfaaNIvtrYSV9nHU=";

/// Fixed update feed. The `latest/download` path always redirects to the asset on
/// the most recent (non-prerelease) GitHub Release.
const FEED_URL: &str =
    "https://github.com/Funput/Funput/releases/latest/download/funput-windows.json";

/// The version this build reports: the single source of truth stamped from the
/// release tag into `Cargo.toml`.
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Upper bound on the downloaded `.exe` size, so a bogus feed cannot make us read
/// unboundedly. The real binary is a few tens of MB.
const MAX_DOWNLOAD_BYTES: u64 = 200 * 1024 * 1024;

/// One parsed entry of the update feed. Unknown fields (e.g. `pub_date`) are
/// ignored by serde.
#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    /// Marketing version of the available build, e.g. `1.2026.2`.
    pub version: String,
    /// Direct download URL of the new `.exe` on the GitHub Release.
    pub url: String,
    /// Base64 Ed25519 signature of the `.exe` bytes (Sparkle `sign_update` output).
    pub ed_signature: String,
    /// Expected size of the `.exe` in bytes; a cheap integrity pre-check.
    pub length: u64,
    /// Optional link to the release notes (shown as "Xem thay đổi").
    #[serde(default)]
    pub notes_url: Option<String>,
}

/// What can go wrong, with the details for a developer. `Display` is what the user reads
/// instead: one short line on the Funput page, under "Chưa cập nhật được", that says what
/// to do about it.
#[derive(Debug)]
pub enum Error {
    Network(String),
    /// Reached, but it answered with this status instead of the file.
    Server(u16),
    BadManifest(String),
    SizeMismatch {
        expected: u64,
        actual: u64,
    },
    BadSignature,
    Replace(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Error::Network(_) => "Hãy kiểm tra mạng rồi thử lại",
            Error::Server(_) | Error::BadManifest(_) => "Máy chủ lỗi, hãy thử lại sau",
            Error::SizeMismatch { .. } => "Tệp tải thiếu, hãy thử lại",
            Error::BadSignature => "Tệp sai chữ ký, hãy thử lại sau",
            Error::Replace(_) => "Hãy tải bản mới từ GitHub",
        })
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// Whether `candidate` is a strictly newer version than this build.
pub fn is_newer(candidate: &str) -> bool {
    version_is_newer(candidate, CURRENT_VERSION)
}

/// The marketing version this build reports.
pub fn current_version() -> &'static str {
    CURRENT_VERSION
}

/// Pure version comparison, split out so it can be unit-tested without a build.
/// Treats unparseable versions as "not newer" (fail safe: never offers junk).
fn version_is_newer(candidate: &str, current: &str) -> bool {
    match (
        semver::Version::parse(candidate),
        semver::Version::parse(current),
    ) {
        (Ok(c), Ok(cur)) => c > cur,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_version_detected() {
        assert!(version_is_newer("1.2026.2", "1.2026.1"));
        assert!(version_is_newer("2.0.0", "1.2026.1"));
    }

    #[test]
    fn same_or_older_is_not_newer() {
        assert!(!version_is_newer("1.2026.1", "1.2026.1"));
        assert!(!version_is_newer("1.2026.0", "1.2026.1"));
    }

    #[test]
    fn unparseable_version_is_not_newer() {
        assert!(!version_is_newer("not-a-version", "1.2026.1"));
        assert!(!version_is_newer("1.2026.2", "garbage"));
    }

    /// The page has one line for it, about 34 characters wide.
    #[test]
    fn an_error_says_what_to_do_and_keeps_the_details_to_itself() {
        let detail = || "io: connection refused".to_string();
        for error in [
            Error::Network(detail()),
            Error::Server(404),
            Error::BadManifest(detail()),
            Error::SizeMismatch {
                expected: 404,
                actual: 1,
            },
            Error::BadSignature,
            Error::Replace(detail()),
        ] {
            let text = error.to_string();
            assert!(text.to_lowercase().contains("hãy"), "{text}");
            assert!(text.chars().count() <= 34, "{text}");
            assert!(!text.contains("refused") && !text.contains("404"), "{text}");
        }
    }

    #[test]
    fn manifest_parses_and_ignores_unknown_fields() {
        let json = r#"{
            "version": "1.2026.2",
            "url": "https://example.com/Funput-1.2026.2.exe",
            "ed_signature": "AAAA",
            "length": 1234,
            "pub_date": "2026-06-26T10:00:00Z",
            "notes_url": "https://example.com/notes"
        }"#;
        let m: Manifest = serde_json::from_str(json).expect("parse");
        assert_eq!(m.version, "1.2026.2");
        assert_eq!(m.length, 1234);
        assert_eq!(m.notes_url.as_deref(), Some("https://example.com/notes"));
    }
}
