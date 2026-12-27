//! The animated look of interactive widgets.
//!
//! A [`Skin`] gives a widget a [`Look`] at rest, under the pointer, pressed
//! and while disabled, and the widget eases between them as its
//! [`VisualState`] (worked out by the shared core) changes. A mono look is
//! a fill, a hairline frame and an ink, and there is no colour to tell
//! states apart by: under the pointer a frame lights, and what is pressed
//! or chosen is **inverted**, black on white for white on black. Text,
//! [`SkinIcon`]s and [`SkinMark`]s inside take the look's ink.
//!
//! The kit's skins are [`BUTTON`], [`BUTTON_FORWARD`], [`KEY`], [`QUIET`],
//! [`CHIP_ON`], [`CHIP_OFF`], [`TOGGLE_ON`] and [`TOGGLE_OFF`];
//! [`DISABLED`] is the disabled look they share.

use bevy::prelude::*;
use headless_ui::{interaction::VisualState, schedule::UiPhase};

mod animate;
mod look;
mod presets;

pub use animate::{SkinEasing, SkinState, skinned};
pub use headless_ui::{
    interaction::{Interactive, interactive},
    paint::{InkIcon as SkinIcon, InkMark as SkinMark, OwnTextColor},
};
pub use look::{EDGE_WIDTH, Look, Shade};
pub use presets::{
    BUTTON, BUTTON_FORWARD, CHIP_OFF, CHIP_ON, DISABLED, KEY, QUIET, TOGGLE_OFF, TOGGLE_ON,
};

/// The looks of a widget at rest, under the pointer, pressed, and while
/// [`InteractionDisabled`](bevy::ui::InteractionDisabled). Widgets ease
/// between them.
///
/// The skin writes the widget's fill and its frame as its
/// [`Paint`](crate::paint::Paint)s of `BackgroundColor` and `BorderColor`,
/// which the kit draws: a write to one of those components is undone in
/// its frame. The text, [`SkinIcon`]s and [`SkinMark`]s inside it are drawn
/// in the look's ink, over any paint of their own: to keep one of your own
/// there, mark it [`OwnTextColor`] and give it a paint of its own.
#[derive(Component, Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(Component, Clone, Default)]
#[require(SkinState)]
pub struct Skin {
    pub idle: Look,
    pub hover: Look,
    pub press: Look,
    pub disabled: Look,
}

impl Default for Skin {
    fn default() -> Self {
        BUTTON
    }
}

impl Skin {
    /// The look for `state`.
    pub const fn look(&self, state: VisualState) -> Look {
        match state {
            VisualState::Idle => self.idle,
            VisualState::Hovered => self.hover,
            VisualState::Pressed => self.press,
            VisualState::Disabled => self.disabled,
        }
    }
}

/// Registers skin easing; the shared core works out the states skins
/// follow.
pub(crate) struct SkinPlugin;

impl Plugin for SkinPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SkinEasing>()
            .register_type::<SkinEasing>()
            .register_type::<Skin>()
            .register_type::<SkinState>()
            .add_systems(Update, animate::animate_skins.in_set(UiPhase::Looks));
    }
}
