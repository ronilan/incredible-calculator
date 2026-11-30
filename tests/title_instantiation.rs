mod common;
use common::*;

use std::rc::Rc;

use incredible::*;
use incredible_calculator::state::State;
use incredible_calculator::ui::screens::{basic, scientific};
use incredible_elements::{Button, Rectangle, Text};

const MODE_BUTTON_FROM_LEFT: isize = 0;
const NAME_FROM_LEFT: isize = 3;

/// The title holds a name plus two buttons: the mode toggle (the gear) and the
/// palette shortcut. Returns them in that order.
fn parts(title: &Rectangle<State>) -> (Rc<Text<State>>, Rc<Button<State>>, Rc<Button<State>>) {
    let name = title.elements().cot::<Text<State>>()[0].clone();
    let buttons = title.elements().cot::<Button<State>>();
    assert_eq!(
        buttons.len(),
        2,
        "title should hold a mode and a setting button"
    );
    (name, buttons[0].clone(), buttons[1].clone())
}

fn on_state(title: &Rectangle<State>, state: &State) {
    title.trigger_on_state(state, &state_event());
}

#[test]
fn the_gear_sits_before_the_name() {
    init_tests();

    for (title, name) in [
        (basic::title::build(), "Basic"),
        (scientific::title::build(), "Scientific"),
    ] {
        title.x(100);
        on_state(&title, &State::new());

        let (name_el, mode_button, _setting) = parts(&title);
        assert_eq!(name_el.get_text(), name);
        assert_eq!(name_el.get_x(), 100 + NAME_FROM_LEFT);
        assert_eq!(mode_button.get_text(), "\u{2699}\u{fe0f}");
        assert_eq!(mode_button.get_x(), 100 + MODE_BUTTON_FROM_LEFT);
    }
}