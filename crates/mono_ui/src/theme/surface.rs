//! The framed panel surfaces are drawn on.

use bevy::prelude::*;

use super::{Tint, tinted};

/// An opaque panel in an even hairline frame.
pub fn panel() -> impl Scene {
    let background = tinted(Tint::SURFACE, BackgroundColor);
    let border = tinted(Tint::EDGE, BorderColor::all);
    bsn! {
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            padding: UiRect::all(px(16)),
            row_gap: px(10),
            border: UiRect::all(px(1)),
        }
        @{background}
        @{border}
    }
}
