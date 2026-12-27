//! Buttons: [`MonoButton`], with any caption, and [`MonoTextButton`],
//! labelled in the display face.

use bevy::{prelude::*, ui_widgets::Button};

use super::Names;
use crate::{
    scroll::TapToActivate,
    skin::{self, Skin},
    theme,
};

/// A skinned button with its caption centred, at least
/// [`theme::TARGET_MIN`] in both directions.
#[derive(SceneComponent, Default, Clone, Reflect)]
#[scene(MonoButtonProps)]
#[reflect(Component, Clone, Default)]
pub struct MonoButton;

/// Props of a [`MonoButton`].
pub struct MonoButtonProps {
    /// What the button shows. Text anywhere in it is drawn in the skin's
    /// text colour, unless marked [`skin::OwnTextColor`]: give text of
    /// your own there that and a `Paint<TextColor>`.
    pub caption: Box<dyn SceneList>,
    pub skin: Skin,
}

impl Default for MonoButtonProps {
    fn default() -> Self {
        Self {
            caption: Box::new(bsn_list! {}),
            skin: skin::BUTTON,
        }
    }
}

impl MonoButton {
    fn scene(props: MonoButtonProps) -> impl Scene {
        bsn! {
            @skin::interactive()
            @skin::skinned(props.skin)
            Button
            TapToActivate
            Node {
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                min_width: px(theme::TARGET_MIN),
                min_height: px(theme::TARGET_MIN),
            }
            Children [ {props.caption} ]
        }
    }
}

/// A [`MonoButton`] labelled in the display face.
#[derive(SceneComponent, Default, Clone, Reflect)]
#[scene(MonoTextButtonProps)]
#[reflect(Component, Clone, Default)]
pub struct MonoTextButton;

/// Props of a [`MonoTextButton`].
pub struct MonoTextButtonProps {
    pub label: String,
    pub skin: Skin,
    pub font_size: FontSize,
}

impl Default for MonoTextButtonProps {
    fn default() -> Self {
        Self {
            label: String::new(),
            skin: skin::BUTTON,
            font_size: theme::FONT_MD,
        }
    }
}

impl MonoTextButton {
    fn scene(props: MonoTextButtonProps) -> impl Scene {
        let color = props.skin.idle.ink;
        let caption = bsn_list! { @theme::display(props.label, props.font_size, color) Names };
        bsn! {
            @MonoButton { @skin: {props.skin}, @caption: {caption} }
        }
    }
}
