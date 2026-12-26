//! Telling how far a download has come while it is being read.

use std::io::{self, Read};

/// Passes a reader through, and calls `tell` each time another whole percent of `total`
/// bytes has gone by. It only counts: how much to read, and whether that was the right
/// amount, stays with the caller.
pub(super) struct Progress<R, F> {
    inner: R,
    total: u64,
    read: u64,
    told: u8,
    tell: F,
}

impl<R: Read, F: FnMut(u8)> Progress<R, F> {
    pub(super) fn new(inner: R, total: u64, tell: F) -> Self {
        Self {
            inner,
            total,
            read: 0,
            told: 0,
            tell,
        }
    }
}

impl<R: Read, F: FnMut(u8)> Read for Progress<R, F> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.read += n as u64;
        let percent = percent(self.read, self.total);
        if percent > self.told {
            self.told = percent;
            (self.tell)(percent);
        }
        Ok(n)
    }
}

/// Whole percents, rounded down, and never past 100 when more comes than was announced.
fn percent(read: u64, total: u64) -> u8 {
    let share = u128::from(read) * 100 / u128::from(total.max(1));
    share.min(100) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hands out `step` bytes at a time, as a network does.
    struct Drip<'a>(&'a [u8], usize);

    impl Read for Drip<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let n = self.1.min(self.0.len()).min(buf.len());
            buf[..n].copy_from_slice(&self.0[..n]);
            self.0 = &self.0[n..];
            Ok(n)
        }
    }

    /// Read by hand: `read_to_end` picks the size of its reads itself.
    fn told(bytes: &[u8], step: usize, total: u64) -> Vec<u8> {
        let mut told = Vec::new();
        let mut read = Vec::new();
        let mut progress = Progress::new(Drip(bytes, step), total, |p| told.push(p));
        let mut buf = [0; 64];
        while let n @ 1.. = progress.read(&mut buf).unwrap() {
            read.extend_from_slice(&buf[..n]);
        }
        assert_eq!(read, bytes, "every byte passes through unchanged");
        told
    }

    #[test]
    fn each_percent_is_told_once_however_small_the_reads() {
        let bytes: Vec<u8> = (0..2000).map(|i| i as u8).collect();
        assert_eq!(told(&bytes, 3, 2000), (1..=100).collect::<Vec<_>>());
    }

    #[test]
    fn large_reads_skip_percents() {
        assert_eq!(told(&[7; 100], 40, 100), [40, 80, 100]);
    }

    #[test]
    fn a_short_download_never_reaches_the_end() {
        assert_eq!(told(&[7; 50], 25, 100), [25, 50]);
    }

    #[test]
    fn a_wrong_length_in_the_feed_is_no_trouble() {
        assert_eq!(told(&[7; 30], 10, 20), [50, 100]);
        assert_eq!(told(&[7; 30], 10, 0), [100]);
        assert_eq!(percent(u64::MAX, u64::MAX), 100);
    }
}
