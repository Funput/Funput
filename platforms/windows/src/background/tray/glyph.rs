//! The tray glyph, drawn from the logo at the exact size the taskbar shows it.
//!
//! The tray used to ship one 32 px PNG with the F in a 19×24 box inside it, and
//! Windows resampled that bitmap to 16, 20 or 24 px. The F came out about 9×12 px
//! at 100 % next to icons that fill their cell, and soft at every scale (#781).
//! Drawing the vector logo at the pixel size [`super::scale`] reports, cropped to
//! the glyph, fixes both: nothing is resampled and the F fills the cell.
//!
//! `examples/render-icon.rs` draws the frames of `icons/icon.ico` with this file, so
//! the executable, its windows and the tray all show the same F.

use resvg::tiny_skia::{Pixmap, PremultipliedColorU8, Transform};
use resvg::usvg::{Options, Resolvers, Tree};

/// The colour logo. The mono glyph is its silhouette painted white: the mono SVG
/// separates the strokes with gaps a third of a pixel wide at 16 px, which draw
/// as grey smudges rather than gaps.
const LOGO_SVG: &[u8] = include_bytes!("../../../icons/logo.svg");

/// Straight (not premultiplied) RGBA for a `px`-square icon, or `None` if the
/// logo fails to parse or has nothing to draw, which a unit test rules out.
pub(super) fn draw(px: u32, mono: bool) -> Option<Vec<u8>> {
    let tree = Tree::from_data(LOGO_SVG, &Options::default(), &Resolvers::default()).ok()?;
    let bounds = tree.root().abs_bounding_box()?;
    let fit = Fit::new(px, bounds.width(), bounds.height());
    let transform = Transform::from_row(
        fit.scale,
        0.0,
        0.0,
        fit.scale,
        fit.left - bounds.x() * fit.scale,
        fit.top - bounds.y() * fit.scale,
    );
    let mut pixmap = Pixmap::new(px, px)?;
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Some(
        pixmap
            .pixels()
            .iter()
            .flat_map(|&p| straight(p, mono))
            .collect(),
    )
}

/// `CreateIcon`, behind `tray_icon::Icon::from_rgba`, takes straight alpha;
/// tiny-skia keeps premultiplied.
fn straight(pixel: PremultipliedColorU8, mono: bool) -> [u8; 4] {
    let c = pixel.demultiply();
    if mono {
        [u8::MAX, u8::MAX, u8::MAX, c.alpha()]
    } else {
        [c.red(), c.green(), c.blue(), c.alpha()]
    }
}

/// Where the glyph's bounding box lands in a `px`-square cell.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fit {
    scale: f32,
    left: f32,
    top: f32,
}

impl Fit {
    /// Tall as the cell allows, one margin (a pixel per 16) clear of the top and
    /// the sides. The bottom gets none: the F ends in a point there, and its
    /// broad top stroke would otherwise make it look like it floats high.
    ///
    /// The top and left edges are whole pixels because both are straight lines
    /// in the logo; a fractional offset would draw each as a two-pixel blur.
    fn new(px: u32, width: f32, height: f32) -> Self {
        let size = px as f32;
        let margin = (px / 16).max(1) as f32;
        let scale = ((size - margin) / height).min((size - 2.0 * margin) / width);
        Self {
            scale,
            left: ((size - width * scale) / 2.0).round(),
            top: margin,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The logo's glyph box, in SVG units.
    fn logo() -> (f32, f32) {
        let tree = Tree::from_data(LOGO_SVG, &Options::default(), &Resolvers::default())
            .expect("logo.svg parses");
        let bounds = tree
            .root()
            .abs_bounding_box()
            .expect("logo.svg has a glyph");
        (bounds.width(), bounds.height())
    }

    #[test]
    fn every_taskbar_size_draws() {
        // 100 % to 300 %: SM_CXSMICON at each scale Settings offers.
        for px in [16, 20, 24, 28, 32, 36, 40, 48] {
            for mono in [false, true] {
                let rgba = draw(px, mono).expect("glyph draws");
                assert_eq!(rgba.len(), (px * px * 4) as usize);
                assert!(rgba.chunks(4).any(|p| p[3] == u8::MAX), "{px} px is blank");
            }
        }
    }

    #[test]
    fn the_glyph_fills_the_cell_height() {
        let (width, height) = logo();
        let fit = Fit::new(16, width, height);
        assert_eq!(fit.top, 1.0);
        assert!((height * fit.scale - 15.0).abs() < 0.01, "15 of 16 px tall");
        let right = fit.left + width * fit.scale;
        assert!(fit.left >= 1.0 && right <= 15.0, "inside the side margins");
    }

    #[test]
    fn the_glyph_is_centred_on_a_whole_pixel() {
        let (width, height) = logo();
        for px in [16, 20, 24, 32, 48] {
            let fit = Fit::new(px, width, height);
            assert_eq!(fit.left.fract(), 0.0);
            let slack = px as f32 - width * fit.scale;
            assert!((fit.left - slack / 2.0).abs() <= 0.5, "{px} px off centre");
        }
    }

    /// Leaves that only touch let the background through where both edges are
    /// smoothed, which shows as a line across the F. The SVG's underlaps prevent it.
    #[test]
    fn no_background_shows_between_the_leaves() {
        let (width, height) = logo();
        for px in [16, 20, 24, 28, 32, 36, 40, 48] {
            let rgba = draw(px, false).expect("glyph draws");
            let fit = Fit::new(px, width, height);
            let left = fit.left as u32;
            // The part of the F where all three leaves lie one above another.
            for x in left..left + (width * fit.scale * 0.45) as u32 {
                let solid: Vec<u32> = (0..px)
                    .filter(|y| rgba[((y * px + x) * 4 + 3) as usize] == u8::MAX)
                    .collect();
                let rows = solid.last().expect("solid") - solid[0] + 1;
                assert_eq!(solid.len() as u32, rows, "{px} px: a gap in column {x}");
            }
        }
    }

    #[test]
    fn mono_is_white_with_the_colour_alpha() {
        let colour = draw(16, false).expect("colour");
        let mono = draw(16, true).expect("mono");
        for (c, m) in colour.chunks(4).zip(mono.chunks(4)) {
            assert_eq!(c[3], m[3]);
            assert_eq!(&m[..3], &[u8::MAX; 3]);
        }
    }

    /// The frames of `icons/icon.ico`: the side, then the image as stored.
    fn exe_icon() -> Vec<(u32, &'static [u8])> {
        let file: &[u8] = include_bytes!("../../../icons/icon.ico");
        let number = |le: &[u8]| le.iter().rev().fold(0, |n, &b| n << 8 | usize::from(b));
        let (entries, _) = file[6..].as_chunks::<16>();
        entries[..number(&file[4..6])]
            .iter()
            .map(|entry| {
                let (len, start) = (number(&entry[8..12]), number(&entry[12..]));
                // 256 does not fit the byte and is stored as 0.
                let px = if entry[0] == 0 { 256 } else { entry[0].into() };
                (px, &file[start..start + len])
            })
            .collect()
    }

    /// A stored image as straight RGBA from the top row down, like [`draw`]'s.
    fn decode(px: u32, image: &[u8]) -> Vec<u8> {
        if let Ok(png) = Pixmap::decode_png(image) {
            return png
                .pixels()
                .iter()
                .flat_map(|&p| straight(p, false))
                .collect();
        }
        let row = px as usize * 4;
        image[40..][..row * px as usize]
            .chunks_exact(row)
            .rev()
            .flat_map(|row| row.as_chunks().0)
            .flat_map(|&[b, g, r, a]| [r, g, b, a])
            .collect()
    }

    #[test]
    fn the_exe_icon_has_a_frame_for_every_size_windows_shows() {
        let frames: Vec<u32> = exe_icon().iter().map(|&(px, _)| px).collect();
        for scale in [100, 125, 150, 175, 200, 225, 250, 300] {
            // At 100 %: title bars and lists, the taskbar, the desktop.
            for px in [16, 24, 32].map(|size| size * scale / 100) {
                assert!(frames.contains(&px), "no {px} px frame, for {scale} %");
            }
        }
        assert!(frames.contains(&256), "no frame for Explorer's large views");
    }

    #[test]
    fn the_exe_icon_is_this_logo() {
        // Colour as it shows, so that nearly clear pixels do not count for more
        // than they are. The slack lets a new resvg round an edge another way.
        let shown =
            |[r, g, b, a]: [u8; 4]| [r, g, b, 255].map(|c| u32::from(c) * u32::from(a) / 255);
        for (px, image) in exe_icon() {
            let (stored, drawn) = (decode(px, image), draw(px, false).expect("glyph draws"));
            assert_eq!(stored.len(), drawn.len(), "{px} px");
            let pixels = std::iter::zip(stored.as_chunks().0, drawn.as_chunks().0);
            let furthest = pixels
                .flat_map(|(&a, &b)| std::iter::zip(shown(a), shown(b)))
                .map(|(a, b)| a.abs_diff(b))
                .max();
            assert!(
                furthest.expect("has pixels") <= 8,
                "the {px} px frame is an old logo: cargo run --example render-icon"
            );
        }
    }
}
