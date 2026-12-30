//! The kit's skins, and the disabled look they share.

use super::{Look, Skin};
use crate::theme::Tint;

/// A widget that can't be used right now: a frame that barely shows.
pub const DISABLED: Look = Look {
    fill: Tint::FILL_IDLE,
    edge: Tint::EDGE_FAINT,
    ink: Tint::TEXT_FAINT,
};

/// Black on white, or white on black under [`Palette::WHITE`](crate::theme::Palette::WHITE).
const INVERTED: Look = Look {
    fill: Tint::FORWARD,
    edge: Tint::FORWARD,
    ink: Tint::INK,
};

/// An action: a hairline frame, lit under the pointer, inverted when
/// pressed.
pub const BUTTON: Skin = Skin {
    idle: Look {
        fill: Tint::FILL_IDLE,
        edge: Tint::EDGE,
        ink: Tint::TEXT,
    },
    hover: Look {
        fill: Tint::FILL_HOVER,
        edge: Tint::POINTER,
        ink: Tint::POINTER,
    },
    press: INVERTED,
    disabled: DISABLED,
};

/// The action a screen leads to: a solid slab, turned back when pressed.
pub const BUTTON_FORWARD: Skin = Skin {
    idle: INVERTED,
    hover: Look {
        fill: Tint::FORWARD_HOVER,
        edge: Tint::FORWARD,
        ink: Tint::INK,
    },
    press: Look {
        fill: Tint::FILL_IDLE,
        edge: Tint::FORWARD,
        ink: Tint::FORWARD,
    },
    disabled: DISABLED,
};

/// A small square control, such as a stepper's.
pub const KEY: Skin = BUTTON;

/// A control with no frame until touched, beside content that has other
/// ways in: a pager's arrows beside a list that swipes.
pub const QUIET: Skin = Skin {
    idle: Look {
        fill: Tint::NONE,
        edge: Tint::NONE,
        ink: Tint::TEXT,
    },
    hover: BUTTON.hover,
    press: BUTTON.press,
    disabled: Look {
        fill: Tint::NONE,
        edge: Tint::NONE,
        ink: Tint::TEXT_FAINT,
    },
};

/// The chosen one of a few options: inverted. Locked, it still shows that
/// it is the one, dimmed.
pub const CHIP_ON: Skin = Skin {
    idle: INVERTED,
    hover: BUTTON_FORWARD.hover,
    press: INVERTED,
    disabled: Look {
        fill: Tint::CHROME_DIM,
        edge: Tint::CHROME_DIM,
        ink: Tint::INK,
    },
};

/// An option that isn't chosen.
pub const CHIP_OFF: Skin = Skin {
    idle: Look {
        ink: Tint::TEXT_MUTED,
        ..BUTTON.idle
    },
    ..BUTTON
};

/// A checked checkbox: its frame lit. The box itself is ticked.
pub const TOGGLE_ON: Skin = Skin {
    idle: Look {
        fill: Tint::FILL_IDLE,
        edge: Tint::POINTER,
        ink: Tint::TEXT,
    },
    ..BUTTON
};

/// An unchecked checkbox.
pub const TOGGLE_OFF: Skin = CHIP_OFF;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Palette, composite, contrast};

    /// Every look that can be used reads: its ink at 4.5:1 over its fill.
    #[test]
    fn every_ink_reads_on_its_fill() {
        for palette in [Palette::BLACK, Palette::WHITE] {
            for skin in [
                BUTTON,
                BUTTON_FORWARD,
                KEY,
                QUIET,
                CHIP_ON,
                CHIP_OFF,
                TOGGLE_ON,
                TOGGLE_OFF,
            ] {
                for look in [skin.idle, skin.hover, skin.press] {
                    let shade = look.resolve(&palette);
                    let ratio = contrast(shade.ink, composite(shade.fill, palette.void));
                    assert!(ratio >= 4.5, "{look:?} is {ratio:.2}:1");
                }
            }
        }
    }

    /// With no colour to say so, a press turns a widget inside out.
    #[test]
    fn a_press_inverts() {
        for palette in [Palette::BLACK, Palette::WHITE] {
            for skin in [BUTTON, BUTTON_FORWARD] {
                let (idle, press) = (skin.idle.resolve(&palette), skin.press.resolve(&palette));
                assert!(contrast(idle.fill, press.fill) > 15.0);
            }
        }
    }
}
