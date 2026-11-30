mod common;
use common::*;

use std::rc::Rc;

use incredible::*;
use incredible_calculator::state::{CalcMode, State};
use incredible_calculator::ui::screens::{basic, scientific};
use incredible_elements::{Button, Rectangle, Text};

const TITLE_WIDTH_BASIC: usize = 28;
const TITLE_WIDTH_SCIENTIFIC: usize = 72;
const MODE_BUTTON_FROM_LEFT: isize = 0;
const NAME_FROM_LEFT: isize = 3;
const SETTING_BUTTON_FROM_RIGHT: isize = 3;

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
fn basic_title_buttons_follow_the_title_when_it_moves() {
    init_tests();

    let title = basic::title::build();
    title.x(100);

    let state = State::new();
    on_state(&title, &state);

    let (name, mode_button, setting_button) = parts(&title);
    let right = 100 + TITLE_WIDTH_BASIC as isize;
    assert_eq!(name.get_x(), 100 + NAME_FROM_LEFT);
    assert_eq!(mode_button.get_x(), 100 + MODE_BUTTON_FROM_LEFT);
    assert_eq!(setting_button.get_x(), right - SETTING_BUTTON_FROM_RIGHT);

    // The containing element can still move after the title's on_state
    // runs; captured children must move with it.
    title.x(200);
    let right = 200 + TITLE_WIDTH_BASIC as isize;
    assert_eq!(name.get_x(), 200 + NAME_FROM_LEFT);
    assert_eq!(mode_button.get_x(), 200 + MODE_BUTTON_FROM_LEFT);
    assert_eq!(setting_button.get_x(), right - SETTING_BUTTON_FROM_RIGHT);
}

#[test]
fn scientific_title_buttons_follow_the_title_when_it_moves() {
    init_tests();

    let title = scientific::title::build();
    title.x(100);

    let mut state = State::new();
    state.calc_mode = CalcMode::Scientific;
    on_state(&title, &state);

    let (name, mode_button, setting_button) = parts(&title);
    let right = 100 + TITLE_WIDTH_SCIENTIFIC as isize;
    assert_eq!(name.get_x(), 100 + NAME_FROM_LEFT);
    assert_eq!(mode_button.get_x(), 100 + MODE_BUTTON_FROM_LEFT);
    assert_eq!(setting_button.get_x(), right - SETTING_BUTTON_FROM_RIGHT);

    title.x(200);
    let right = 200 + TITLE_WIDTH_SCIENTIFIC as isize;
    assert_eq!(name.get_x(), 200 + NAME_FROM_LEFT);
    assert_eq!(mode_button.get_x(), 200 + MODE_BUTTON_FROM_LEFT);
    assert_eq!(setting_button.get_x(), right - SETTING_BUTTON_FROM_RIGHT);
}