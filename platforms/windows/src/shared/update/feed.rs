//! Fetching the update feed and the new executable.
//!
//! The manifest lives at a fixed `releases/latest/download/…` URL: a redirect to
//! the asset rather than the REST API, so there is no rate limit and no token.

use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use ureq::tls::TlsConfig;

use super::progress::Progress;
use super::{Error, FEED_URL, MAX_DOWNLOAD_BYTES, Manifest, Result};

/// How long the server may send nothing. The whole download has no limit: on a slow
/// line it takes as long as it takes, and only silence says that it is over.
const SILENCE: Duration = Duration::from_secs(30);

/// The feed URL, allowing a debug-build override (`FUNPUT_UPDATE_FEED`) so the
/// end-to-end flow can be tested against a local manifest before tagging.
fn feed_url() -> String {
    #[cfg(debug_assertions)]
    if let Ok(url) = std::env::var("FUNPUT_UPDATE_FEED") {
        return url;
    }
    FEED_URL.to_string()
}

/// A shared HTTP agent with sane timeouts. Built per call (cheap) so the update
/// thread owns it and nothing lingers on the main app.
///
/// TLS runs on ring, named here because ureq is built without a default crypto
/// provider (see Cargo.toml); without it the first request would panic.
fn agent(silence: Duration) -> ureq::Agent {
    // rustls 0.23.48 deprecates ring's provider for lacking post-quantum key
    // exchange. That matters little here: the downloaded .exe is trusted through
    // its Ed25519 signature, not through TLS. Revisit when rustls 0.24 drops it.
    #[allow(deprecated)]
    let tls = TlsConfig::builder()
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(60)))
        .timeout_per_read(Some(silence))
        .build()
        .into()
}

/// Fetch and parse the update manifest from the GitHub Release feed.
pub fn fetch_manifest() -> Result<Manifest> {
    let mut resp = agent(SILENCE).get(&feed_url()).call().map_err(refused)?;
    // `read_to_string` caps the body at ureq's default 10MB: ample for a small
    // JSON manifest and a guard against a runaway feed.
    let body = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| Error::Network(e.to_string()))?;
    serde_json::from_str(&body).map_err(|e| Error::BadManifest(e.to_string()))
}

/// Download the `.exe` bytes, enforcing the manifest's expected length. `on_percent`
/// hears of every whole percent on the way.
pub fn download(url: &str, expected_len: u64, on_percent: impl FnMut(u8)) -> Result<Vec<u8>> {
    download_within(SILENCE, url, expected_len, on_percent)
}

fn download_within(
    silence: Duration,
    url: &str,
    expected_len: u64,
    on_percent: impl FnMut(u8),
) -> Result<Vec<u8>> {
    let resp = agent(silence).get(url).call().map_err(refused)?;
    receive(resp.into_body().into_reader(), expected_len, on_percent)
}

/// An answer that is not the file is the server's trouble; anything else is the way there.
fn refused(error: ureq::Error) -> Error {
    match error {
        ureq::Error::StatusCode(code) => Error::Server(code),
        other => Error::Network(other.to_string()),
    }
}

/// Read the whole body, which must be exactly as long as the manifest says.
fn receive(body: impl Read, expected_len: u64, on_percent: impl FnMut(u8)) -> Result<Vec<u8>> {
    let mut bytes = Vec::with_capacity(expected_len.min(MAX_DOWNLOAD_BYTES) as usize);
    Progress::new(body, expected_len, on_percent)
        .take(MAX_DOWNLOAD_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|e| Error::Network(e.to_string()))?;

    let actual = bytes.len() as u64;
    if actual != expected_len {
        return Err(Error::SizeMismatch {
            expected: expected_len,
            actual,
        });
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    /// Downloads 500 bytes from a server on this machine that sends `parts` of 100 with
    /// a pause of `gap` before each, and then holds the line open without a word.
    fn from_slow_server(parts: usize, gap: Duration, silence: Duration) -> (Result<Vec<u8>>, u8) {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/Funput.exe", server.local_addr().unwrap());
        let (done, wait) = std::sync::mpsc::channel::<()>();
        let sending = thread::spawn(move || {
            let (mut line, _) = server.accept().unwrap();
            let _ = line.read(&mut [0; 2048]);
            line.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 500\r\n\r\n")
                .unwrap();
            for _ in 0..parts {
                thread::sleep(gap);
                line.write_all(&[1; 100]).unwrap();
            }
            let _ = wait.recv();
        });
        let mut percent = 0;
        let got = download_within(silence, &url, 500, |p| percent = p);
        drop(done);
        sending.join().unwrap();
        (got, percent)
    }

    #[test]
    fn a_server_that_goes_silent_is_given_up() {
        let (got, percent) = from_slow_server(2, Duration::ZERO, Duration::from_millis(300));
        assert!(matches!(got, Err(Error::Network(_))), "{got:?}");
        assert_eq!(percent, 40);
    }

    /// The five pauses together are longer than the silence allowed.
    #[test]
    fn a_slow_download_is_not_given_up() {
        let (got, _) = from_slow_server(5, Duration::from_millis(250), Duration::from_secs(1));
        assert_eq!(got.unwrap().len(), 500);
    }

    #[test]
    fn a_download_of_another_length_is_refused() {
        let mut last = 0;
        let whole = receive(&[1u8; 500][..], 500, |p| last = p).unwrap();
        assert_eq!((whole.len(), last), (500, 100));

        for sent in [499, 501] {
            let body = vec![1u8; sent];
            assert!(matches!(
                receive(&body[..], 500, |_| {}),
                Err(Error::SizeMismatch { expected: 500, actual }) if actual == sent as u64
            ));
        }
    }

    #[test]
    fn a_connection_that_breaks_is_a_network_error() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::ConnectionReset.into())
            }
        }
        assert!(matches!(
            receive(Broken, 500, |_| {}),
            Err(Error::Network(_))
        ));
    }

    #[test]
    fn an_answer_without_the_file_is_not_blamed_on_the_network() {
        assert!(matches!(
            refused(ureq::Error::StatusCode(404)),
            Error::Server(404)
        ));
        assert!(matches!(
            refused(ureq::Error::HostNotFound),
            Error::Network(_)
        ));
    }
}
