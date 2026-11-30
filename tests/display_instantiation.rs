mod common;
use common::*;

use incredible::*;
use incredible_calculator::state::State;
use incredible_calculator::ui::screens::scientific::display;
use incredible_elements::{Rectangle, Text};

fn on_state(display: &Rectangle<State>, state: &State) {
    let event = state_event();
    propagate(display, state, &event);
}

fn propagate(el: &dyn ElementTrait<State>, state: &State, event: &EventState<State>) {
    for sub in el.elements().iter() {
        propagate(sub.as_ref(), state, event);
    }
    el.trigger_on_state(state, event);
}

#[test]
fn display_builds_a_history_and_a_digit_field() {
    init_tests();

    let display = display::build();
    on_state(&display, &State::new());

    let texts = display.elements().cot::<Text<State>>();
    assert_eq!(texts.len(), 2, "display should hold history and digits");
}