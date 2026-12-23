//! The picture on a quick setting, the same for every kind of them.

use slint::Image;

use crate::QuickFace;

pub(super) enum Face {
    /// An SVG; the flyout gives it its colour. See [`icon!`].
    Icon(&'static [u8]),
    /// One or two letters, for what a drawing cannot say as well.
    Glyph(&'static str),
}

/// The [`Face::Icon`] drawn in `ui/control_center/keys/<name>.svg`.
macro_rules! icon {
    ($name:literal) => {
        $crate::ui::control_center::quick::face::Face::Icon(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/ui/control_center/keys/",
            $name,
            ".svg"
        )))
    };
}
pub(super) use icon;

impl Face {
    pub fn show(&self) -> QuickFace {
        match self {
            Self::Icon(svg) => QuickFace {
                icon: Image::load_from_svg_data(svg).unwrap_or_default(),
                ..Default::default()
            },
            Self::Glyph(glyph) => QuickFace {
                glyph: (*glyph).into(),
                ..Default::default()
            },
        }
    }

    #[cfg(test)]
    pub fn draws(&self) -> bool {
        match self {
            Self::Icon(svg) => Image::load_from_svg_data(svg).is_ok(),
            Self::Glyph(glyph) => (1..=2).contains(&glyph.chars().count()),
        }
    }
}
