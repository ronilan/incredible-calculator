mod common;
use common::*;

use std::rc::Rc;

use incredible::*;
use incredible_calculator::state::{CalcMode, State};
use incredible_calculator::ui::screens::{basic, scientific};
use incredible_elements::{Button, Rectangle, Text};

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

#[test]
fn the_theme_shortcut_is_shift_t() {
    init_tests();

    for title in [basic::title::build(), scientific::title::build()] {
        let mut state = State::new();
        let (_name, _mode_button, setting_button) = parts(&title);

        setting_button.trigger_on_key(&mut state, &key_event(Key::Char('t')));
        assert_eq!(state.theme_index, 0);

        setting_button.trigger_on_key(&mut state, &key_event(Key::Char('T')));
        assert_eq!(state.theme_index, 1);
    }
}

#[test]
fn mode_buttons_switch_the_calculator_mode() {
    init_tests();

    let title = basic::title::build();
    let mut state = State::new();
    let (_name, mode_button, _setting) = parts(&title);
    mode_button.trigger_on_mouse(&mut state, &click(mode_button.get_x(), mode_button.get_y()));
    assert_eq!(state.calc_mode, CalcMode::Scientific);

    let title = scientific::title::build();
    let mut state = State::new();
    state.calc_mode = CalcMode::Scientific;
    let (_name, mode_button, _setting) = parts(&title);
    mode_button.trigger_on_mouse(&mut state, &click(mode_button.get_x(), mode_button.get_y()));
    assert_eq!(state.calc_mode, CalcMode::Basic);
}
#[test]
fn setting_button_click_cycles_theme() {
    init_tests();

    let title = basic::title::build();
    let mut state = State::new();
    let (_name, _mode_button, setting_button) = parts(&title);

    // Make button clickable
    setting_button.status().computed_showed.set(true);
    setting_button.container().effective_bounds.set(&Bounds::new(
        setting_button.get_x(),
        setting_button.get_y(),
        setting_button.get_width(),
        setting_button.get_height(),
    ));

    let x = setting_button.get_x();
    let y = setting_button.get_y();
    setting_button.trigger_on_mouse(&mut state, &click(x, y));
    assert_eq!(state.theme_index, 1);
}

#[test]
fn scientific_setting_button_click_cycles_theme() {
    init_tests();

    let title = scientific::title::build();
    let mut state = State::new();
    state.calc_mode = CalcMode::Scientific;
    let (_name, _mode_button, setting_button) = parts(&title);

    setting_button.status().computed_showed.set(true);
    setting_button.container().effective_bounds.set(&Bounds::new(
        setting_button.get_x(),
        setting_button.get_y(),
        setting_button.get_width(),
        setting_button.get_height(),
    ));

    let x = setting_button.get_x();
    let y = setting_button.get_y();
    setting_button.trigger_on_mouse(&mut state, &click(x, y));
    assert_eq!(state.theme_index, 1);
}
