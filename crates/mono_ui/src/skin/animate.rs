//! Skins in motion: [`skinned`] draws a widget in its skin's resting look,
//! and every frame each skinned widget eases ([`SkinEasing`]) towards the
//! look of its interaction state.

use bevy::prelude::*;
use headless_ui::{
    interaction::VisualState,
    paint::{ContentInk, ContentPainter, Ink, Paint},
    schedule::NextFrame,
};

use super::{EDGE_WIDTH, Shade, Skin};
use crate::theme::{Palette, tinted};

/// The colours currently on screen, between two [`Skin`] looks while
/// easing.
#[derive(Component, Clone, Copy, Default, Reflect)]
#[reflect(Component, Clone, Default)]
#[require(VisualState, ContentInk)]
pub struct SkinState(pub(super) Option<Shade>);

impl SkinState {
    /// What is on screen, once it has been drawn.
    pub fn shown(&self) -> Option<Shade> {
        self.0
    }
}

/// The frame every skinned widget is drawn with. Colours come from the
/// [`Skin`].
pub fn skinned(skin: Skin) -> impl Scene {
    let fill = tinted(skin.idle.fill, BackgroundColor);
    let border = tinted(skin.idle.edge, BorderColor::all);
    bsn! {
        skin
        Node { border: UiRect::all(px(EDGE_WIDTH)) }
        @{fill}
        @{border}
    }
}

/// How fast skinned widgets ease towards a new look, as a rate per second:
/// what is left to go shrinks by `e^-rate` each second. Insert your own to
/// change it; [`SkinEasing::DEFAULT`] unless you do.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(Resource, Clone, Default, PartialEq)]
pub struct SkinEasing {
    pub rate: f32,
}

impl SkinEasing {
    /// Most of the way (95%) in a twelfth of a second: an inversion that
    /// lingers half way is grey on grey.
    pub const DEFAULT: SkinEasing = SkinEasing { rate: 36.0 };

    /// Easing that is most of the way (95%) there after `seconds`, as a CSS
    /// transition of that duration would be. No time at all is no easing;
    /// endless seconds never get anywhere, and ask for no frame.
    pub fn from_seconds(seconds: f32) -> SkinEasing {
        // e^-3 is 5% left.
        let rate = if seconds > 0.0 {
            3.0 / seconds
        } else {
            f32::INFINITY
        };
        SkinEasing { rate }
    }

    /// How far to go towards the target in a frame of `delta` seconds.
    fn step(self, delta: f32) -> f32 {
        if self.rate.is_infinite() {
            // No easing, even in a frame that takes no time.
            1.0
        } else {
            1.0 - (-self.rate * delta).exp()
        }
    }
}

impl Default for SkinEasing {
    fn default() -> Self {
        Self::DEFAULT
    }
}

type SkinQuery<'w> = (
    Entity,
    &'w Skin,
    &'w VisualState,
    &'w mut SkinState,
    &'w mut ContentInk,
    &'w mut Paint<BackgroundColor>,
    &'w mut Paint<BorderColor>,
);

/// Eases every skinned widget towards the look of its interaction state and
/// colours what is inside it to match. Asks for the next frame while a
/// widget is still easing.
pub(super) fn animate_skins(
    mut widgets: Query<SkinQuery>,
    mut painter: ContentPainter,
    (palette, easing): (Res<Palette>, Res<SkinEasing>),
    mut next: NextFrame,
) {
    let t = easing.step(next.step());
    let mut moving = false;
    for (entity, skin, state, mut shown, mut ink, mut fill, mut border) in &mut widgets {
        if ink.0.is_none() && shown.0.is_some() {
            // An ink taken away and given back, or given anew as none:
            // what the widget showed is gone with it, so it is drawn again.
            shown.0 = None;
        }
        let target = skin.look(*state).resolve(&palette);
        let look = match shown.0 {
            Some(current) if current == target => continue,
            Some(current) if current.distance(&target) > 0.002 => current.mix(&target, t),
            _ => target,
        };
        moving |= easing.rate > 0.0 && look != target;
        if shown.0 == Some(look) {
            // An ease that didn't move the look has nothing new to draw.
            continue;
        }
        shown.0 = Some(look);
        fill.0.0 = look.fill;
        border.0 = BorderColor::all(look.edge);
        let content = Ink {
            text: look.ink,
            mark: look.ink,
        };
        ink.0 = Some(content);
        painter.paint(entity, content);
    }
    next.ask_if(moving);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_in_seconds_is_most_of_the_way_there_in_time() {
        let there = SkinEasing::from_seconds(0.12).step(0.12);
        assert!((there - 0.95).abs() < 1e-3, "{there}");
        assert_eq!(SkinEasing::from_seconds(0.12).step(0.0), 0.0);
        for none in [0.0, -0.0, -1.0] {
            assert_eq!(SkinEasing::from_seconds(none).step(0.0), 1.0);
        }
        assert_eq!(SkinEasing::from_seconds(f32::INFINITY).step(1.0), 0.0);
    }
}
