//! Render `icons/icon.ico`, the icon `Funput.exe` carries, from `icons/logo.svg`.
//!
//!   cargo run --example render-icon
//!
//! Run it after the logo changes and commit the result. Windows shows a frame as it
//! is when one has the size it wants, and otherwise shrinks a larger one with hardly
//! any smoothing (#802), so there is a frame for every size it asks for from 100 %
//! to 300 %. The tray's own code draws them all.

use std::path::Path;

use resvg::tiny_skia::{ColorU8, Pixmap};

#[path = "../src/background/tray/glyph.rs"]
mod glyph;

/// The display scales Windows offers up to 300 %.
const SCALES: [u32; 8] = [100, 125, 150, 175, 200, 225, 250, 300];

/// Icon sizes at 100 %: title bars and lists, the taskbar, the desktop.
const SIZES: [u32; 3] = [16, 24, 32];

/// The largest an icon can be, which Windows shrinks for anything not listed above.
const LARGEST: u32 = 256;

fn main() -> std::io::Result<()> {
    let mut sizes: Vec<u32> = SCALES
        .iter()
        .flat_map(|scale| SIZES.map(|size| size * scale / 100))
        .chain([LARGEST])
        .collect();
    sizes.sort_unstable();
    sizes.dedup();

    let frames: Vec<_> = sizes.iter().map(|&px| (px, frame(px))).collect();
    let file = ico(&frames);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("icons/icon.ico");
    std::fs::write(&path, &file)?;
    println!("{}: {} bytes, {sizes:?} px", path.display(), file.len());
    Ok(())
}

/// The file: a directory of the frames, then the frames in the same order.
fn ico(frames: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    for field in [0, 1, frames.len() as u16] {
        out.extend(field.to_le_bytes());
    }
    let mut offset = 6 + 16 * frames.len();
    for (px, data) in frames {
        // One byte per side; 256 does not fit and is written as 0.
        out.extend([*px as u8, *px as u8, 0, 0, 1, 0, 32, 0]);
        out.extend((data.len() as u32).to_le_bytes());
        out.extend((offset as u32).to_le_bytes());
        offset += data.len();
    }
    for (_, data) in frames {
        out.extend(data);
    }
    out
}

/// Only the largest frame is a PNG: not every reader of an `.ico` expects one in the
/// small sizes, and there it saves little.
fn frame(px: u32) -> Vec<u8> {
    let rgba = glyph::draw(px, false).expect("logo.svg draws");
    if px == LARGEST {
        png(px, &rgba)
    } else {
        bitmap(px, &rgba)
    }
}

fn png(px: u32, rgba: &[u8]) -> Vec<u8> {
    let mut pixmap = Pixmap::new(px, px).expect("size is not zero");
    for (pixel, &[r, g, b, a]) in pixmap.pixels_mut().iter_mut().zip(rgba.as_chunks().0) {
        *pixel = ColorU8::from_rgba(r, g, b, a).premultiply();
    }
    pixmap.encode_png().expect("PNG encodes to memory")
}

/// A `BITMAPINFOHEADER`, the pixels as BGRA, then a mask with a bit set for each
/// transparent pixel. Rows run bottom to top.
fn bitmap(px: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    // Header size, width, and a height that counts the mask as well.
    for field in [40, px, px * 2] {
        out.extend(field.to_le_bytes());
    }
    // One plane of 32 bits; the zeros say uncompressed and leave the rest unset.
    out.extend([1, 0, 32, 0]);
    out.extend([0; 24]);

    let (pixels, _) = rgba.as_chunks::<4>();
    let rows = || pixels.chunks_exact(px as usize).rev();
    for row in rows() {
        out.extend(row.iter().flat_map(|&[r, g, b, a]| [b, g, r, a]));
    }
    for row in rows() {
        // Mask rows are padded to a multiple of 32 bits.
        let mut mask = vec![0u8; px.div_ceil(32) as usize * 4];
        for (x, pixel) in row.iter().enumerate() {
            if pixel[3] == 0 {
                mask[x / 8] |= 0x80 >> (x % 8);
            }
        }
        out.extend(mask);
    }
    out
}
