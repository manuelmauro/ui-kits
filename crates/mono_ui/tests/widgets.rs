//! mono_ui's controls, spawned in an app as a game would: they lay out as
//! touch targets, sit on the shared headless parts, and say their state
//! without colour.

use bevy::{
    prelude::*,
    ui::{Checked, InteractionDisabled},
    ui_widgets::{Activate, Button, RadioButton},
};
use headless_ui::interaction::{Interactive, VisualState};
use mono_ui::{
    MonoUiPlugin,
    controls::{
        CheckTick, MonoCheckbox, MonoChoice, MonoPager, MonoStepper, MonoTextButton, StepperValue,
    },
    headless::{Choice, Pager, Stepper, StepperKey, stepper_self_update},
    paint::Paint,
    skin::{self, Skin, SkinState},
    theme::{self, Palette, TARGET_MIN},
};
use ui_testkit::{all, frames, layout_app_at, load_faces};

/// An app laying out its UI in a 400 × 800 dp window at scale 2, with the
/// kit and its faces loaded.
fn app() -> App {
    let mut app = layout_app_at(400, 800, 2.0, MonoUiPlugin);
    app.add_observer(stepper_self_update);
    load_faces(&mut app, theme::FACES);
    app
}

fn spawn(app: &mut App, scenes: impl SceneList) {
    app.world_mut().commands().spawn_scene(bsn! {
        Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Start }
        Children [ {scenes} ]
    });
    frames(app, 3);
}

/// Every control, and every key and option inside one, is a touch target
/// at least 48 dp both ways.
#[test]
fn every_control_is_a_touch_target() {
    let mut app = app();
    spawn(
        &mut app,
        bsn_list! {
            @MonoTextButton { @label: "Go" }
            --
            @MonoCheckbox { @label: "Sound" }
            --
            @MonoChoice { @options: vec!["A".into(), "B".into()] }
            --
            @MonoStepper
            Stepper { value: 2, min: 1, max: 5 }
            --
            @MonoPager
            Pager { pages: 3 }
        },
    );
    let targets = all::<Or<(With<Interactive>, With<RadioButton>)>>(&mut app);
    // A button, a checkbox, two options, two keys and two arrows.
    assert_eq!(targets.len(), 8);
    for target in targets {
        let node = app.world().get::<ComputedNode>(target).unwrap();
        let size = node.size() * node.inverse_scale_factor;
        assert!(
            size.x >= TARGET_MIN - 0.01 && size.y >= TARGET_MIN - 0.01,
            "a target is {size}"
        );
    }
}

/// A stepper is the shared headless one: its + key steps the value, which
/// is written in its label, and turns itself off at the top of its range.
#[test]
fn a_stepper_steps_by_the_shared_headless_stepper() {
    let mut app = app();
    spawn(
        &mut app,
        bsn_list! {
            @MonoStepper { @suffix: " cards" }
            Stepper { value: 2, min: 1, max: 3 }
        },
    );
    let up = all::<With<StepperKey>>(&mut app)
        .into_iter()
        .find(|&e| app.world().get::<StepperKey>(e) == Some(&StepperKey::Up))
        .unwrap();
    app.world_mut().trigger(Activate { entity: up });
    frames(&mut app, 2);
    let value = all::<With<StepperValue>>(&mut app)[0];
    assert_eq!(app.world().get::<Text>(value).unwrap().0, "3 cards");
    assert!(app.world().entity(up).contains::<InteractionDisabled>());
}

/// Checking a checkbox ticks its box, and unchecking it takes the tick
/// away: the tick says it, not a colour.
#[test]
fn a_checked_checkbox_is_ticked() {
    let mut app = app();
    spawn(&mut app, bsn_list! { @MonoCheckbox { @label: "Sound" } });
    let checkbox = all::<With<MonoCheckbox>>(&mut app)[0];
    let tick = all::<With<CheckTick>>(&mut app)[0];
    let shown = |app: &App| *app.world().get::<Visibility>(tick).unwrap();
    assert_eq!(shown(&app), Visibility::Hidden);
    app.world_mut().entity_mut(checkbox).insert(Checked);
    frames(&mut app, 1);
    assert_eq!(shown(&app), Visibility::Inherited);
    assert_eq!(app.world().get::<Skin>(checkbox), Some(&skin::TOGGLE_ON));
    app.world_mut().entity_mut(checkbox).remove::<Checked>();
    frames(&mut app, 1);
    assert_eq!(shown(&app), Visibility::Hidden);
}

/// A choice set from code inverts the option it chooses.
#[test]
fn the_chosen_option_is_inverted() {
    let mut app = app();
    spawn(
        &mut app,
        bsn_list! {
            @MonoChoice { @options: vec!["Easy".into(), "Hard".into()] }
            Choice { selected: 0 }
        },
    );
    let choice = all::<With<MonoChoice>>(&mut app)[0];
    app.world_mut().get_mut::<Choice>(choice).unwrap().selected = 1;
    frames(&mut app, 60);
    let fills: Vec<Color> = all::<With<RadioButton>>(&mut app)
        .into_iter()
        .map(|e| app.world().get::<BackgroundColor>(e).unwrap().0)
        .collect();
    let palette = Palette::BLACK;
    assert_eq!(fills, [palette.fill_idle, palette.forward]);
}

/// A widget settles on the look of its state, its text with it, and then
/// writes nothing more.
#[test]
fn a_disabled_button_settles_on_its_look() {
    let mut app = app();
    spawn(&mut app, bsn_list! { @MonoTextButton { @label: "Go" } });
    let button = all::<With<Button>>(&mut app)[0];
    app.world_mut()
        .entity_mut(button)
        .insert(InteractionDisabled);
    frames(&mut app, 60);
    let want = skin::BUTTON.disabled.resolve(&Palette::BLACK);
    let world = app.world();
    assert_eq!(
        world.get::<VisualState>(button),
        Some(&VisualState::Disabled)
    );
    let shown = world.get::<SkinState>(button).unwrap().shown();
    assert_eq!(shown, Some(want));
    let paint = world.get::<Paint<BackgroundColor>>(button).unwrap();
    assert_eq!(paint.0.0, want.fill);
    let text = world.get::<Children>(button).unwrap()[0];
    assert_eq!(world.get::<TextColor>(text).unwrap().0, want.ink);
}
