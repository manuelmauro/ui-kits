//! The settings of the same tea party, in black and white.

use bevy::{prelude::*, ui::InteractionDisabled};
use mono_ui::{
    containers::{rule, screen_root},
    controls::{Choice, MonoCheckbox, MonoChoice, MonoPager, MonoStepper, MonoTextButton},
    headless::{Pager, Stepper},
    scroll::MonoScroll,
    skin,
    theme::{self, Tint},
};

/// The settings of a tea party game.
pub fn tea_party() -> impl Scene {
    bsn! {
        @screen_root()
        Children [
            @MonoScroll
            Node {
                flex_grow: 1.,
                min_height: px(0),
                padding: UiRect::new(px(20), px(20), px(28), px(28)),
                row_gap: px(22),
            }
            Children [
                @theme::display("TEA PARTY", theme::FONT_3XL, Tint::CHROME)
                --
                @theme::panel()
                Children [
                    @theme::caption("YOUR TABLE")
                    --
                    @MonoChoice { @options: vec!["TEA".into(), "COFFEE".into(), "COCOA".into()] }
                    Choice { selected: 0 }
                    --
                    @rule()
                    --
                    @MonoCheckbox { @label: "EXTRA HONEY", @checked: true }
                    --
                    @MonoCheckbox { @label: "A SLICE OF LEMON" }
                    --
                    @MonoStepper { @suffix: " CUPS" }
                    Stepper { value: 2, min: 1, max: 6 }
                ]
                --
                @MonoPager
                Pager { pages: 3 }
                --
                @MonoTextButton { @label: "LATER" }
                Node { height: px(56) }
                --
                @MonoTextButton { @label: "POUR THE TEA", @skin: skin::BUTTON_FORWARD }
                Node { height: px(56) }
                --
                @MonoTextButton { @label: "SOLD OUT" }
                InteractionDisabled
            ]
        ]
    }
}

/// A scrolling list of `rows` checkboxes.
pub fn list(rows: usize) -> impl Scene {
    let rows: Vec<_> = (0..rows)
        .map(|row| {
            let label = format!("OPTION {row}");
            bsn! { @MonoCheckbox { @label: label } }
        })
        .collect();
    bsn! {
        @screen_root()
        Children [
            @MonoScroll
            Node { flex_grow: 1., min_height: px(0) }
            Children [ {rows} ]
        ]
    }
}
