//! Interactive widgets, drawn with [`skin`](crate::skin)s on top of Bevy's
//! headless widgets and the shared [`headless`](crate::headless) parts.
//!
//! Each is a scene component: spawn it with `@MonoButton { @skin: ..., }`,
//! setting only the props you need, and patch in a `Node` to size it.
//! Controls activate on a tap (see
//! [`TapToActivate`](crate::scroll::TapToActivate)). Buttons trigger
//! `Activate`; checkboxes `ValueChange<bool>`; a [`MonoChoice`] chooses
//! itself and triggers [`ChoiceChanged`]; a [`MonoPager`] triggers
//! [`PageChanged`](crate::headless::PageChanged) and a [`MonoStepper`]
//! `ValueChange<i64>`. Add `InteractionDisabled` to turn a widget off.
//!
//! To assistive technology each control is named by what it says, as in
//! the other kits.

use bevy::prelude::*;
pub(crate) use headless_ui::a11y::Names;

mod button;
mod checkbox;
mod choice;
mod pager;
mod stepper;

pub use button::{MonoButton, MonoButtonProps, MonoTextButton, MonoTextButtonProps};
pub use checkbox::{CheckBox, CheckTick, MonoCheckbox, MonoCheckboxProps};
pub use choice::{Choice, ChoiceChanged, ChoiceOption, MonoChoice, MonoChoiceProps};
pub use pager::{MonoPager, MonoPagerProps, PagerLabel};
pub use stepper::{MonoStepper, MonoStepperProps, StepperValue};

pub(crate) struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<MonoButton>()
            .register_type::<MonoTextButton>()
            .register_type::<MonoCheckbox>()
            .register_type::<CheckBox>()
            .register_type::<CheckTick>()
            .register_type::<MonoPager>()
            .register_type::<PagerLabel>()
            .register_type::<MonoStepper>()
            .register_type::<StepperValue>()
            .register_type::<MonoChoice>()
            .add_observer(choice::restyle_chosen)
            .add_observer(choice::restyle_unchosen)
            .add_systems(
                Update,
                (pager::label_pagers, stepper::label_steppers)
                    .in_set(headless_ui::schedule::UiPhase::Behaviour),
            );
    }
}
