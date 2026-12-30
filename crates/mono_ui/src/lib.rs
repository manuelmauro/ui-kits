//! A black and white UI kit for Bevy games: hairline frames, solid fills
//! and inversion, and no colour at all, so that a game's own art is the
//! only colour on screen.
//!
//! It is neon_ui's and pastel_ui's sibling, drawn over the same headless
//! core (`headless_ui`): they behave alike to the finger, the mouse, the
//! keyboard and the screen reader, and differ only in how they look. The
//! shared parts are re-exported here under the same names the others use:
//! [`a11y`], [`anim`], [`focus`], [`grip`], [`headless`], [`interaction`],
//! [`layout`], [`overscroll`], [`paint`], [`popup`], [`redraw`],
//! [`safe_area`] and [`schedule`], so a game names only its kit.
//!
//! - [`theme`]: the [`Palette`](theme::Palette), white on black or black
//!   on white, the faces, the shared mobile-first tokens and panels.
//! - [`skin`]: [`Skin`](skin::Skin)s that say everything by a frame and an
//!   inversion.
//! - [`controls`]: buttons, checkboxes, choices, steppers and pagers.
//! - [`containers`]: screen roots, dividers, callouts and modal panels.
//! - [`scroll`]: a column that scrolls.
//!
//! The kit is mobile first, like its siblings: sizes are in dp, controls
//! are at least 48 dp both ways, text follows the player's text size, and
//! the palettes' text meets 4.5:1 and their frames 3:1. Add
//! [`MonoUiPlugins`].

use bevy::{
    app::{PluginGroup, PluginGroupBuilder},
    asset::embedded_asset,
    input_focus::tab_navigation::TabNavigationPlugin,
    picking::cursor::CursorIconPlugin,
    prelude::*,
};
pub use headless_ui::{
    ResponsivePlugin, a11y, anim, export_android_safe_area, focus, grip, headless, interaction,
    layout, overscroll, paint, popup, redraw, safe_area, schedule,
};

pub mod containers;
pub mod controls;
pub mod scroll;
pub mod skin;
pub mod theme;

/// The kit, the Bevy plugins it needs that `DefaultPlugins` leaves out (tab
/// navigation and cursor icons), and [`ResponsivePlugin`]. Disable those
/// that another plugin group adds too (`bevy_feathers`' does).
pub struct MonoUiPlugins;

impl PluginGroup for MonoUiPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(TabNavigationPlugin)
            .add(CursorIconPlugin)
            .add(MonoUiPlugin)
            .add(ResponsivePlugin)
    }
}

/// The kit alone: palette, fonts, skins and controls, over the shared
/// headless core. Usually added through [`MonoUiPlugins`].
pub struct MonoUiPlugin;

impl Plugin for MonoUiPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "fonts/BarlowSemiCondensed-Medium.ttf");
        embedded_asset!(app, "fonts/BarlowSemiCondensed-Bold.ttf");
        app.add_plugins((
            headless_ui::HeadlessUiPlugin,
            theme::ThemePlugin,
            skin::SkinPlugin,
            controls::ControlsPlugin,
            containers::ContainersPlugin,
        ))
        .register_type::<scroll::MonoScroll>();
    }
}
