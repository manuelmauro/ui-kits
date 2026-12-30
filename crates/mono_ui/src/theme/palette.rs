//! The colours, of which there are none: the [`Palette`] of [`Role`]s the
//! kit draws with, in greys, the [`Tint`]s widgets are given, and scenes
//! worked out from the palette as they spawn.

use bevy::{ecs::template::template, prelude::*};
#[cfg(test)]
use headless_ui::color::{composite, contrast};
use headless_ui::{
    color::{rgb, rgba},
    paint::{Paint, Paintable},
};

/// What a colour of the [`Palette`] is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Reflect)]
#[reflect(Clone, PartialEq, Hash)]
pub enum Role {
    /// The interface's own chrome: titles, dividers, a callout's stripe.
    Chrome,
    /// Chrome at rest or faded: what is chosen and locked.
    ChromeDim,
    /// What the pointer or the keyboard is on.
    Pointer,
    /// The way forward, and what is pressed or chosen: a solid fill.
    Forward,
    /// [`Role::Forward`] under the pointer, as a fill.
    ForwardHover,
    /// Text on a [`Role::Forward`] fill.
    Ink,
    /// The page, behind everything.
    Void,
    /// Panels: opaque.
    Surface,
    /// Dims what is behind a modal.
    Backdrop,
    /// Hairline frames.
    Edge,
    /// Frames that should barely show.
    EdgeFaint,
    /// A widget's fill at rest and under the pointer.
    FillIdle,
    FillHover,
    Text,
    TextMuted,
    /// The least important text, still 4.5:1 against the surfaces.
    TextFaint,
}

/// The game's colours, one per [`Role`]. The kit draws with this resource;
/// insert your own to restyle every widget.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(Resource, Clone, Default, PartialEq)]
pub struct Palette {
    pub chrome: Color,
    pub chrome_dim: Color,
    pub pointer: Color,
    pub forward: Color,
    pub forward_hover: Color,
    pub ink: Color,
    pub void: Color,
    pub surface: Color,
    pub backdrop: Color,
    pub edge: Color,
    pub edge_faint: Color,
    pub fill_idle: Color,
    pub fill_hover: Color,
    pub text: Color,
    pub text_muted: Color,
    pub text_faint: Color,
}

impl Palette {
    /// White on black: the default, and what sets off art that shines.
    pub const BLACK: Palette = Palette {
        chrome: rgb(255, 255, 255),
        chrome_dim: rgb(128, 128, 128),
        pointer: rgb(255, 255, 255),
        forward: rgb(255, 255, 255),
        forward_hover: rgb(214, 214, 214),
        ink: rgb(0, 0, 0),
        void: rgb(0, 0, 0),
        surface: rgb(12, 12, 12),
        backdrop: rgba(0, 0, 0, 0.78),
        edge: rgb(128, 128, 128),
        edge_faint: rgb(48, 48, 48),
        fill_idle: rgb(0, 0, 0),
        fill_hover: rgb(32, 32, 32),
        text: rgb(242, 242, 242),
        text_muted: rgb(166, 166, 166),
        text_faint: rgb(130, 130, 130),
    };

    /// Black on white.
    pub const WHITE: Palette = Palette {
        chrome: rgb(0, 0, 0),
        chrome_dim: rgb(110, 110, 110),
        pointer: rgb(0, 0, 0),
        forward: rgb(0, 0, 0),
        forward_hover: rgb(56, 56, 56),
        ink: rgb(255, 255, 255),
        void: rgb(255, 255, 255),
        surface: rgb(250, 250, 250),
        backdrop: rgba(255, 255, 255, 0.82),
        edge: rgb(118, 118, 118),
        edge_faint: rgb(212, 212, 212),
        fill_idle: rgb(255, 255, 255),
        fill_hover: rgb(232, 232, 232),
        text: rgb(16, 16, 16),
        text_muted: rgb(84, 84, 84),
        text_faint: rgb(104, 104, 104),
    };

    /// The colour playing `role`.
    pub const fn get(&self, role: Role) -> Color {
        match role {
            Role::Chrome => self.chrome,
            Role::ChromeDim => self.chrome_dim,
            Role::Pointer => self.pointer,
            Role::Forward => self.forward,
            Role::ForwardHover => self.forward_hover,
            Role::Ink => self.ink,
            Role::Void => self.void,
            Role::Surface => self.surface,
            Role::Backdrop => self.backdrop,
            Role::Edge => self.edge,
            Role::EdgeFaint => self.edge_faint,
            Role::FillIdle => self.fill_idle,
            Role::FillHover => self.fill_hover,
            Role::Text => self.text,
            Role::TextMuted => self.text_muted,
            Role::TextFaint => self.text_faint,
        }
    }

    /// The palette of `world`, or [`Palette::BLACK`] if it has none.
    pub fn of(world: &World) -> &Palette {
        world.get_resource::<Palette>().unwrap_or(&Palette::BLACK)
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self::BLACK
    }
}

/// A colour given to the kit: a [`Role`] of the [`Palette`], or a fixed
/// colour, either with its alpha replaced.
///
/// ```ignore
/// theme::text("READY", theme::FONT_MD, Tint::POINTER);
/// theme::text("READY", theme::FONT_MD, Color::WHITE);
/// BackgroundColor(Tint::CHROME.with_alpha(0.12).resolve(&palette));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(Clone, Default, PartialEq)]
pub struct Tint {
    source: TintSource,
    alpha: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(Clone, PartialEq)]
enum TintSource {
    Color(Color),
    Role(Role),
}

impl Tint {
    pub const CHROME: Tint = Tint::role(Role::Chrome);
    pub const CHROME_DIM: Tint = Tint::role(Role::ChromeDim);
    pub const POINTER: Tint = Tint::role(Role::Pointer);
    pub const FORWARD: Tint = Tint::role(Role::Forward);
    pub const FORWARD_HOVER: Tint = Tint::role(Role::ForwardHover);
    pub const INK: Tint = Tint::role(Role::Ink);
    pub const VOID: Tint = Tint::role(Role::Void);
    pub const SURFACE: Tint = Tint::role(Role::Surface);
    pub const BACKDROP: Tint = Tint::role(Role::Backdrop);
    pub const EDGE: Tint = Tint::role(Role::Edge);
    pub const EDGE_FAINT: Tint = Tint::role(Role::EdgeFaint);
    pub const FILL_IDLE: Tint = Tint::role(Role::FillIdle);
    pub const FILL_HOVER: Tint = Tint::role(Role::FillHover);
    pub const TEXT: Tint = Tint::role(Role::Text);
    pub const TEXT_MUTED: Tint = Tint::role(Role::TextMuted);
    pub const TEXT_FAINT: Tint = Tint::role(Role::TextFaint);
    /// Nothing at all.
    pub const NONE: Tint = Tint::color(Color::NONE);

    /// The palette's colour for `role`.
    pub const fn role(role: Role) -> Tint {
        Tint {
            source: TintSource::Role(role),
            alpha: None,
        }
    }

    /// A fixed colour, whatever the palette.
    pub const fn color(color: Color) -> Tint {
        Tint {
            source: TintSource::Color(color),
            alpha: None,
        }
    }

    /// The same colour with its alpha replaced by `alpha`.
    pub const fn with_alpha(self, alpha: f32) -> Tint {
        Tint {
            alpha: Some(alpha),
            ..self
        }
    }

    /// The colour this tint is under `palette`.
    pub fn resolve(&self, palette: &Palette) -> Color {
        let color = match self.source {
            TintSource::Color(color) => color,
            TintSource::Role(role) => palette.get(role),
        };
        match self.alpha {
            Some(alpha) => color.with_alpha(alpha),
            None => color,
        }
    }
}

/// The palette's text colour.
impl Default for Tint {
    fn default() -> Self {
        Tint::TEXT
    }
}

impl From<Color> for Tint {
    fn from(color: Color) -> Self {
        Tint::color(color)
    }
}

impl From<Role> for Tint {
    fn from(role: Role) -> Self {
        Tint::role(role)
    }
}

/// A colour component worked out from the game's [`Palette`] as the
/// scene spawns, as its [`Paint`]: the kit draws it, dimmed under a fade.
/// It doesn't follow a later change of the palette.
///
/// ```ignore
/// bsn! { Node @{theme::themed(|p| BackgroundColor(p.surface))} }
/// ```
pub fn themed<C: Paintable>(
    component: impl Fn(&Palette) -> C + Clone + Send + Sync + 'static,
) -> impl Scene {
    template(move |context| Ok(Paint(component(Palette::of(context.entity.world())))))
}

/// The colour of a tint, as a colour component's [`Paint`], worked out as
/// the scene spawns: `tinted(Tint::EDGE, BorderColor::all)`.
pub fn tinted<C: Paintable>(
    tint: impl Into<Tint>,
    component: impl Fn(Color) -> C + Clone + Send + Sync + 'static,
) -> impl Scene {
    let tint = tint.into();
    themed(move |palette| component(tint.resolve(palette)))
}

/// Keeps the shared parts that draw something (focus rings and the
/// overscroll glow) in the palette.
pub(super) fn light_shared_parts(
    palette: Res<Palette>,
    mut ring: ResMut<headless_ui::focus::FocusRing>,
    mut glow: ResMut<headless_ui::overscroll::OverscrollGlow>,
) {
    // Only on a real change: a ring restyled is written to every ring
    // that shows.
    if ring.color != palette.pointer {
        ring.color = palette.pointer;
    }
    glow.set_if_neq(headless_ui::overscroll::OverscrollGlow(palette.chrome));
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROLES: [Role; 16] = [
        Role::Chrome,
        Role::ChromeDim,
        Role::Pointer,
        Role::Forward,
        Role::ForwardHover,
        Role::Ink,
        Role::Void,
        Role::Surface,
        Role::Backdrop,
        Role::Edge,
        Role::EdgeFaint,
        Role::FillIdle,
        Role::FillHover,
        Role::Text,
        Role::TextMuted,
        Role::TextFaint,
    ];

    /// The kit draws in greys alone: colour is the game's.
    #[test]
    fn the_palettes_have_no_colour() {
        for palette in [Palette::BLACK, Palette::WHITE] {
            for role in ROLES {
                let color = palette.get(role).to_srgba();
                assert!(
                    color.red == color.green && color.green == color.blue,
                    "{role:?}"
                );
            }
        }
    }

    /// Text reads at 4.5:1 and the frames that identify controls at 3:1
    /// (WCAG 1.4.3 and 1.4.11), over the page, panels and widgets' fills.
    #[test]
    fn the_palettes_meet_wcag_contrast() {
        for p in [Palette::BLACK, Palette::WHITE] {
            for background in [p.void, composite(p.surface, p.void), p.fill_idle] {
                for (role, least) in [
                    (Role::Text, 4.5),
                    (Role::TextMuted, 4.5),
                    (Role::TextFaint, 4.5),
                    (Role::Chrome, 4.5),
                    (Role::Edge, 3.0),
                    (Role::Forward, 3.0),
                    (Role::Pointer, 3.0),
                ] {
                    let ratio = contrast(p.get(role), background);
                    assert!(ratio >= least, "{role:?} is {ratio:.2}:1, under {least}:1");
                }
            }
            for fill in [p.forward, p.forward_hover] {
                assert!(contrast(p.ink, fill) >= 4.5);
            }
        }
    }

    #[test]
    fn a_tint_is_a_role_of_the_palette_or_a_fixed_colour() {
        let palette = Palette::WHITE;
        assert_eq!(Tint::POINTER.resolve(&palette), palette.pointer);
        assert_eq!(Tint::from(Color::WHITE).resolve(&palette), Color::WHITE);
        assert_eq!(
            Tint::POINTER.with_alpha(0.5).resolve(&palette),
            palette.pointer.with_alpha(0.5)
        );
        assert_eq!(Tint::from(Role::Pointer), Tint::POINTER);
    }

    #[test]
    fn the_palette_of_a_world_is_the_games_or_black() {
        let mut world = World::new();
        assert_eq!(Palette::of(&world), &Palette::BLACK);
        world.insert_resource(Palette::WHITE);
        assert_eq!(Palette::of(&world), &Palette::WHITE);
    }
}
