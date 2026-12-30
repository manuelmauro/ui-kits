//! [`MonoCheckbox`]: a labelled check box, ticked while checked.

use bevy::{prelude::*, ui::Checked, ui_widgets::Checkbox};

use super::Names;
use crate::{
    scroll::TapToActivate,
    skin::{self, Skin, SkinMark},
    theme,
};

/// A labelled check box, ticked and its frame lit while checked.
///
/// Like Bevy's headless [`Checkbox`] it is controlled: activating it
/// triggers a `ValueChange<bool>`, and the game's observer inserts or
/// removes [`Checked`] (or refuses the change). The look follows
/// [`Checked`].
#[derive(SceneComponent, Default, Clone, Reflect)]
#[scene(MonoCheckboxProps)]
#[reflect(Component, Clone, Default)]
pub struct MonoCheckbox;

/// Props of a [`MonoCheckbox`].
#[derive(Default)]
pub struct MonoCheckboxProps {
    pub label: String,
    /// Whether it starts checked.
    pub checked: bool,
}

/// The square box of a [`MonoCheckbox`].
#[derive(Component, Clone, Copy, Default, Reflect)]
#[reflect(Component, Clone, Default)]
pub struct CheckBox;

/// The solid square inside a [`MonoCheckbox`]'s box, shown while checked.
#[derive(Component, Clone, Copy, Default, Reflect)]
#[reflect(Component, Clone, Default)]
pub struct CheckTick;

impl MonoCheckbox {
    fn scene(props: MonoCheckboxProps) -> impl Scene {
        let skin = skin_of(props.checked);
        let ink = skin.idle.ink;
        let checked = props.checked.then_some(bsn! { Checked });
        let visibility = tick_visibility(props.checked);
        bsn! {
            @skin::interactive()
            @skin::skinned(skin)
            Checkbox
            TapToActivate
            @{checked}
            on(on_checked_insert)
            on(on_checked_remove)
            Node {
                min_width: px(theme::TARGET_MIN),
                min_height: px(theme::TARGET_MIN),
                padding: UiRect::axes(px(12), px(6)),
                column_gap: px(10),
                align_items: AlignItems::Center,
            }
            Children [
                Node {
                    width: px(20),
                    height: px(20),
                    flex_shrink: 0.,
                    border: UiRect::all(px(1.5)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                }
                CheckBox
                SkinMark
                Children [
                    // All border, which is what a mark's ink draws.
                    Node { width: px(10), height: px(10), border: UiRect::all(px(5)) }
                    CheckTick
                    SkinMark
                    visibility
                ]
                --
                @theme::display(props.label, theme::FONT_MD, ink)
                Names
            ]
        }
    }
}

fn skin_of(checked: bool) -> Skin {
    if checked {
        skin::TOGGLE_ON
    } else {
        skin::TOGGLE_OFF
    }
}

fn tick_visibility(checked: bool) -> Visibility {
    if checked {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

type Boxes<'w, 's> = Query<'w, 's, &'static mut Skin, With<MonoCheckbox>>;
type Ticks<'w, 's> = Query<'w, 's, &'static mut Visibility, With<CheckTick>>;

fn on_checked_insert(
    insert: On<Insert<Checked>>,
    boxes: Boxes,
    ticks: Ticks,
    children: Query<&Children>,
) {
    restyle(insert.entity, true, boxes, ticks, children);
}

fn on_checked_remove(
    remove: On<Remove<Checked>>,
    boxes: Boxes,
    ticks: Ticks,
    children: Query<&Children>,
) {
    restyle(remove.entity, false, boxes, ticks, children);
}

fn restyle(
    entity: Entity,
    checked: bool,
    mut boxes: Boxes,
    mut ticks: Ticks,
    children: Query<&Children>,
) {
    let Ok(mut skin) = boxes.get_mut(entity) else {
        return;
    };
    *skin = skin_of(checked);
    for part in children.iter_descendants(entity) {
        if let Ok(mut visibility) = ticks.get_mut(part) {
            *visibility = tick_visibility(checked);
        }
    }
}
