//! What a skin is made of: the [`Look`] of a widget in one state, and the
//! [`Shade`] a look resolves to under a palette.

use bevy::{color::Mix, prelude::*};

use crate::theme::{Palette, Tint};

/// The width of a skinned widget's frame, in dp.
pub const EDGE_WIDTH: f32 = 1.0;

/// How a widget looks in one interaction state.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(Clone, PartialEq)]
pub struct Look {
    pub fill: Tint,
    /// The hairline frame.
    pub edge: Tint,
    /// Text, icons and marks anywhere inside the widget, except under
    /// [`OwnTextColor`](super::OwnTextColor) or another skinned widget.
    pub ink: Tint,
}

impl Look {
    /// The colours of this look under `palette`.
    pub fn resolve(&self, palette: &Palette) -> Shade {
        Shade {
            fill: self.fill.resolve(palette),
            edge: self.edge.resolve(palette),
            ink: self.ink.resolve(palette),
        }
    }
}

/// A [`Look`] under a [`Palette`]: the colours on screen.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(Clone, PartialEq)]
pub struct Shade {
    pub fill: Color,
    pub edge: Color,
    pub ink: Color,
}

impl Shade {
    /// `t` of the way to `other`.
    pub(super) fn mix(&self, other: &Shade, t: f32) -> Shade {
        Shade {
            fill: self.fill.mix(&other.fill, t),
            edge: self.edge.mix(&other.edge, t),
            ink: self.ink.mix(&other.ink, t),
        }
    }

    pub(super) fn distance(&self, other: &Shade) -> f32 {
        let color = |a: Color, b: Color| {
            let (a, b) = (a.to_linear().to_vec4(), b.to_linear().to_vec4());
            (a - b).abs().max_element()
        };
        color(self.fill, other.fill)
            .max(color(self.edge, other.edge))
            .max(color(self.ink, other.ink))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skin::BUTTON;

    #[test]
    fn a_mix_runs_from_one_look_to_the_other() {
        let palette = Palette::BLACK;
        let (from, to) = (
            BUTTON.idle.resolve(&palette),
            BUTTON.press.resolve(&palette),
        );
        assert!(from.mix(&to, 0.0).distance(&from) < 1e-6);
        assert!(from.mix(&to, 1.0).distance(&to) < 1e-6);
        let halfway = from.mix(&to, 0.5);
        assert!(halfway.distance(&from) > 0.0 && halfway.distance(&to) > 0.0);
    }

    /// How far apart two looks are is their largest difference, whichever
    /// part it is in.
    #[test]
    fn looks_are_as_far_apart_as_their_largest_difference() {
        let base = Shade {
            fill: Color::BLACK,
            edge: Color::BLACK,
            ink: Color::BLACK,
        };
        let grey = Color::linear_rgb(0.25, 0.25, 0.25);
        for apart in [
            Shade { fill: grey, ..base },
            Shade { edge: grey, ..base },
            Shade { ink: grey, ..base },
        ] {
            assert!((base.distance(&apart) - 0.25).abs() < 1e-6);
        }
    }
}
