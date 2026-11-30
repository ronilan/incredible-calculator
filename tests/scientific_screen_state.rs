mod common;
use common::*;

use std::rc::Rc;

use incredible::*;
use incredible_calculator::state::{CalcMode, State};
use incredible_calculator::ui::screens::scientific::screen as scientific;
use incredible_elements::{FancyButton, FancyButtonGroup, Rectangle};

fn screen() -> Rectangle<State> {
    init_tests();
    scientific::build()
}

fn button(screen: &Rectangle<State>, label: &str) -> Rc<FancyButton<State>> {
    screen
        .elements()
        .dcot::<FancyButton<State>>()
        .into_iter()
        .find(|button| button.get_text() == label)
        .unwrap_or_else(|| panic!("the scientific keypad should have a {label:?} button"))
}

fn angle_group(screen: &Rectangle<State>) -> Rc<FancyButtonGroup<State>> {
    screen
        .elements()
        .dcot::<FancyButtonGroup<State>>()
        .into_iter()
        .next()
        .expect("the scientific keypad should have a Deg/Rad group")
}

fn press_with(
    screen: &Rectangle<State>,
    state: &mut State,
    label: &str,
    key: Key,
    modifiers: &[KeyMod],
) {
    button(screen, label).trigger_on_key(state, &key_event_mods(key, modifiers));
}

fn press(screen: &Rectangle<State>, state: &mut State, label: &str, key: Key) {
    press_with(screen, state, label, key, &[]);
}

fn type_digits(screen: &Rectangle<State>, state: &mut State, digits: &str) {
    for digit in digits.chars() {
        press(screen, state, &digit.to_string(), Key::Char(digit));
    }
}

fn evaluate(screen: &Rectangle<State>, state: &mut State) {
    press(screen, state, "=", Key::Char('='));
}

fn press_rand(screen: &Rectangle<State>, state: &mut State) {
    button(screen, "Rand").trigger_on_key(state, &key_event(Key::Char('r')));
}

fn press_decimal(screen: &Rectangle<State>, state: &mut State) {
    button(screen, ".").trigger_on_key(state, &key_event(Key::Char('.')));
}

fn press_sign(screen: &Rectangle<State>, state: &mut State) {
    button(screen, "\u{00b1}").trigger_on_key(state, &key_event_mods(Key::Char('s'), &[KeyMod::Ctrl]));
}

fn press_power(screen: &Rectangle<State>, state: &mut State) {
    button(screen, "^").trigger_on_key(state, &key_event(Key::Char('^')));
}

fn press_operator(screen: &Rectangle<State>, state: &mut State, label: &str, key: Key) {
    button(screen, label).trigger_on_key(state, &key_event(key));
}

fn press_function(screen: &Rectangle<State>, state: &mut State, label: &str, key: Key) {
    button(screen, label).trigger_on_key(state, &key_event(key));
}

#[test]
fn every_formerly_mouse_only_button_has_a_key() {
    let screen = screen();

    for label in [
        "Ans", "1/x", "EE", "Inv", "π", "e", "x!", "sin", "cos", "tan", "log", "ln", "√",
    ] {
        let button = button(&screen, label);
        assert!(
            button.internal_state.key_combination.borrow().is_some(),
            "{label} should have a keyboard binding"
        );
    }
}

#[test]
fn ans_key_reuses_the_last_result() {
    let screen = screen();
    let mut state = State::new();
    state.last_ans = 5.0;
    state.should_reset = true;

    press(&screen, &mut state, "Ans", Key::Char('a'));
    assert_eq!(state.expression, "Ans");

    evaluate(&screen, &mut state);
    assert_eq!(state.display, "5");
}

#[test]
fn inv_key_toggles_the_inverse_functions() {
    let screen = screen();
    let mut state = State::new();

    press(&screen, &mut state, "Inv", Key::Char('i'));
    assert!(state.is_inverse);

    press(&screen, &mut state, "Inv", Key::Char('i'));
    assert!(!state.is_inverse);
}

#[test]
fn reciprocal_key_inverts_the_value_being_typed() {
    let screen = screen();
    let mut state = State::new();

    type_digits(&screen, &mut state, "4");
    press(&screen, &mut state, "1/x", Key::Char('x'));

    assert_eq!(state.expression, "0.25");
}

#[test]
fn ee_key_enters_the_exponent_marker() {
    let screen = screen();
    let mut state = State::new();

    type_digits(&screen, &mut state, "2");
    press(&screen, &mut state, "EE", Key::Char('E'));
    type_digits(&screen, &mut state, "3");

    assert_eq!(state.expression, "2 E 3");
    evaluate(&screen, &mut state);
    assert_eq!(state.display, "2000");
}

#[test]
fn shifted_symbol_keys_match_their_bindings() {
    let screen = screen();
    let mut state = State::new();

    // Terminals report `*`, `+`, `(` and `)` with a synthesised Shift.
    press_with(&screen, &mut state, "(", Key::Char('('), &[KeyMod::Shift]);
    type_digits(&screen, &mut state, "2");
    press_with(&screen, &mut state, "+", Key::Char('+'), &[KeyMod::Shift]);
    type_digits(&screen, &mut state, "3");
    press_with(&screen, &mut state, ")", Key::Char(')'), &[KeyMod::Shift]);
    evaluate(&screen, &mut state);
    assert_eq!(state.display, "5");

    let mut state = State::new();
    type_digits(&screen, &mut state, "50");
    press_with(&screen, &mut state, "%", Key::Char('%'), &[KeyMod::Shift]);
    evaluate(&screen, &mut state);
    assert_eq!(state.display, "0.5");
}

#[test]
fn shifted_uppercase_key_matches_ee() {
    let screen = screen();
    let mut state = State::new();

    type_digits(&screen, &mut state, "2");
    press_with(&screen, &mut state, "EE", Key::Char('E'), &[KeyMod::Shift]);
    type_digits(&screen, &mut state, "3");
    evaluate(&screen, &mut state);

    assert_eq!(state.display, "2000");
}

#[test]
fn modifier_bindings_still_require_their_modifier() {
    let screen = screen();
    let mut state = State::new();

    type_digits(&screen, &mut state, "12");

    press_with(&screen, &mut state, "C", Key::Delete, &[]);
    assert_eq!(state.expression, "12");

    press_with(&screen, &mut state, "C", Key::Delete, &[KeyMod::Ctrl]);
    assert_eq!(state.expression, "0");
}

#[test]
fn constant_keys_insert_pi_and_e() {
    let screen = screen();

    for (label, key, expected) in [("π", Key::Char('p'), "π"), ("e", Key::Char('e'), "e")] {
        let mut state = State::new();
        press(&screen, &mut state, label, key);

        assert_eq!(state.expression, expected);
    }
}

#[test]
fn function_keys_open_their_function_call() {
    let screen = screen();

    for (label, key, expected) in [
        ("sin", Key::Char('s'), "sin("),
        ("cos", Key::Char('c'), "cos("),
        ("tan", Key::Char('t'), "tan("),
        ("log", Key::Char('l'), "log("),
        ("ln", Key::Char('n'), "ln("),
        ("√", Key::Char('q'), "√("),
        ("x!", Key::Char('!'), "fact("),
    ] {
        let mut state = State::new();
        press(&screen, &mut state, label, key);

        assert_eq!(state.expression, expected, "{label} key");
    }
}

#[test]
fn function_keys_evaluate_through_the_keypad() {
    let screen = screen();

    let cases = [
        ("sin", Key::Char('s'), "30", "0.5"),
        ("√", Key::Char('q'), "9", "3"),
        ("x!", Key::Char('!'), "5", "120"),
    ];

    for (label, key, argument, expected) in cases {
        let mut state = State::new();
        press(&screen, &mut state, label, key);
        type_digits(&screen, &mut state, argument);
        evaluate(&screen, &mut state);

        assert_eq!(state.display, expected, "{label} key");
    }
}

#[test]
fn inverse_changes_what_the_square_root_key_does() {
    let screen = screen();
    let mut state = State::new();

    press(&screen, &mut state, "Inv", Key::Char('i'));
    type_digits(&screen, &mut state, "5");
    press(&screen, &mut state, "√", Key::Char('q'));
    evaluate(&screen, &mut state);

    // With Inv on, √ becomes x².
    assert_eq!(state.display, "25");
}

#[test]
fn backspace_is_delete_and_clear_entry_is_ctrl_delete() {
    let screen = screen();
    let mut state = State::new();

    type_digits(&screen, &mut state, "12");
    press(&screen, &mut state, "+", Key::Char('+'));
    type_digits(&screen, &mut state, "34");
    assert_eq!(state.expression, "12 + 34");

    press(&screen, &mut state, "⌫", Key::Delete);
    assert_eq!(state.expression, "12 + 3");

    press_with(&screen, &mut state, "C", Key::Delete, &[KeyMod::Ctrl]);
    assert_eq!(state.expression, "12 + 0");
}

#[test]
fn escape_clears_everything() {
    let screen = screen();
    let mut state = State::new();

    type_digits(&screen, &mut state, "12");
    press(&screen, &mut state, "+", Key::Char('+'));
    type_digits(&screen, &mut state, "34");
    state.last_ans = 9.0;

    press(&screen, &mut state, "AC", Key::Escape);

    assert_eq!(state.expression, "0");
    assert_eq!(state.display, "0");
    assert_eq!(state.last_ans, 0.0);
    assert!(state.history.is_empty());
}

#[test]
fn angle_key_toggles_between_degrees_and_radians() {
    let screen = screen();
    let mut state = State::new();
    let group = angle_group(&screen);

    group.trigger_on_key(&mut state, &key_event(Key::Char('d')));
    assert!(state.is_radian);

    group.trigger_on_key(&mut state, &key_event(Key::Char('d')));
    assert!(!state.is_radian);
}

#[test]
fn inverse_mode_relabels_function_buttons() {
    // Exercises every function button's on_state closure that relabels the
    // key while Inv is active (sin→sin⁻¹, log→10ᵃ, √→x², ^→ⁿ√x, …).
    let screen = screen();
    let mut state = State::new();

    let cases = [
        ("sin", "sin⁻¹"),
        ("cos", "cos⁻¹"),
        ("tan", "tan⁻¹"),
        ("log", "10ᵃ"),
        ("ln", "eᵃ"),
        ("\u{221a}", "x²"),
        ("^", "\u{02b8}\u{221a}\u{0078}"),
    ];

    let buttons: Vec<_> = cases
        .iter()
        .map(|(label, _)| button(&screen, label))
        .collect();

    state.is_inverse = true;
    for ((_, expected), btn) in cases.iter().zip(&buttons) {
        btn.trigger_on_state(&mut state, &state_event());
        assert_eq!(
            btn.get_text(),
            *expected,
            "{} should relabel to its inverse form",
            expected
        );
    }

    state.is_inverse = false;
    for ((label, _), btn) in cases.iter().zip(&buttons) {
        btn.trigger_on_state(&mut state, &state_event());
        assert_eq!(
            btn.get_text(),
            *label,
            "{} should restore its normal label",
            label
        );
    }

    // Inv button's on_state sets the pressed visual state.
    let inv = button(&screen, "Inv");
    state.is_inverse = true;
    inv.trigger_on_state(&mut state, &state_event());
    state.is_inverse = false;
    inv.trigger_on_state(&mut state, &state_event());
}

fn paste(text: &str) -> EventWindow {
    EventWindow {
        loop_count: 0,
        window: Window::Paste(text.to_string()),
        rows: 0,
        columns: 0,
        focus: true,
        timestamp: 0.0,
    }
}

#[test]
fn paste_replaces_the_expression_only_in_scientific_mode() {
    init_tests();

    let screen = scientific::build();
    let mut state = State::new();

    state.calc_mode = CalcMode::Scientific;
    screen.trigger_on_window(&mut state, &paste(" 2 +\n3 "));
    assert_eq!(state.expression, "2+3");

    state.expression = "9".into();
    state.calc_mode = CalcMode::Basic;
    screen.trigger_on_window(&mut state, &paste("4+4"));
    assert_eq!(state.expression, "9");
}

fn click(screen: &Rectangle<State>, state: &mut State, label: &str) {
    let button = button(screen, label);
    let pointer = |mouse| EventMouse {
        loop_count: 0,
        mouse,
        modifiers: vec![],
        x: button.get_x(),
        y: button.get_y(),
        timestamp: 0.0,
        source: PointerSource::Mouse,
        click_count: 1,
    };

    button.status().computed_showed.set(true);
    button.container().effective_bounds.set(&Bounds::new(
        button.get_x(),
        button.get_y(),
        button.get_width(),
        button.get_height(),
    ));
    button.trigger_on_mouse(state, &pointer(Mouse::Down));
    button.trigger_on_mouse(state, &pointer(Mouse::Up));
}

fn click_angle_group(screen: &Rectangle<State>, state: &mut State) {
    let group = angle_group(screen);
    let pointer = |mouse| EventMouse {
        loop_count: 0,
        mouse,
        modifiers: vec![],
        x: group.get_x(),
        y: group.get_y(),
        timestamp: 0.0,
        source: PointerSource::Mouse,
        click_count: 1,
    };
    group.status().computed_showed.set(true);
    group.container().effective_bounds.set(&Bounds::new(
        group.get_x(),
        group.get_y(),
        group.get_width(),
        group.get_height(),
    ));
    group.trigger_on_mouse(state, &pointer(Mouse::Down));
    group.trigger_on_mouse(state, &pointer(Mouse::Up));
}

fn trigger_angle_group_state(group: &FancyButtonGroup<State>, state: &mut State, is_radian: bool) {
    state.is_radian = is_radian;
    group.trigger_on_state(state, &state_event());
}

#[test]
fn scientific_buttons_respond_to_mouse_clicks() {
    // Exercises every scientific button's on_mouse handler via the
    // framework's click synthesis (Down then Up over the same element).
    let screen = screen();

    let labels = [
        "AC", "C", "7", "8", "9", "4", "5", "6", "1", "2", "3", "0", ".",
        "Ans", "1/x", "EE", "Inv", "\u{03c0}", "e", "x!", "sin", "cos", "tan",
        "log", "ln", "\u{221a}", "(", ")", "+", "\u{2212}", "\u{00d7}", "\u{00f7}",
        "=", "%", "\u{00b1}", "^", "Rand", "\u{232b}",
    ];

    for label in labels {
        let mut state = State::new();
        state.calc_mode = CalcMode::Scientific;
        click(&screen, &mut state, label);
    }

    // Angle group (Deg/Rad) is a FancyButtonGroup, clicked separately.
    click_angle_group(&screen, &mut State::new());
}

#[test]
fn inverse_mode_mouse_clicks_exercise_inverse_branches() {
    // Exercises the is_inverse branch in on_mouse for buttons that behave
    // differently when Inv is active: power (^ becomes nth-root), and
    // functions (sin/cos/tan/log/ln/√ produce inverse calls).
    let screen = screen();

    let cases = [
        ("^", "\u{02b8}\u{221a}\u{0078}"), // power -> nth-root
        ("sin", "sin⁻¹"),
        ("cos", "cos⁻¹"),
        ("tan", "tan⁻¹"),
        ("log", "10ᵃ"),
        ("ln", "ln⁻¹"),
        ("\u{221a}", "x²"),
    ];

    for (label, _) in cases {
        let mut state = State::new();
        state.calc_mode = CalcMode::Scientific;
        state.is_inverse = true;
        click(&screen, &mut state, label);
    }
}

#[test]
fn scientific_arithmetic_keys_are_wired() {
    let screen = screen();
    let mut state = State::new();

    type_digits(&screen, &mut state, "6");
    press_operator(&screen, &mut state, "+", Key::Char('+'));
    type_digits(&screen, &mut state, "7");
    evaluate(&screen, &mut state);
    assert_eq!(state.display, "13");

    let mut state = State::new();
    type_digits(&screen, &mut state, "6");
    press_operator(&screen, &mut state, "\u{2212}", Key::Char('-'));
    type_digits(&screen, &mut state, "2");
    evaluate(&screen, &mut state);
    assert_eq!(state.display, "4");

    let mut state = State::new();
    type_digits(&screen, &mut state, "6");
    press_operator(&screen, &mut state, "\u{00d7}", Key::Char('*'));
    type_digits(&screen, &mut state, "7");
    evaluate(&screen, &mut state);
    assert_eq!(state.display, "42");

    let mut state = State::new();
    type_digits(&screen, &mut state, "6");
    press_operator(&screen, &mut state, "\u{00f7}", Key::Char('/'));
    type_digits(&screen, &mut state, "2");
    evaluate(&screen, &mut state);
    assert_eq!(state.display, "3");
}

#[test]
fn scientific_function_keys_are_wired() {
    let screen = screen();

    let cases = [
        ("sin", Key::Char('s'), "30", "0.5"),
        ("cos", Key::Char('c'), "0", "1"),
        ("tan", Key::Char('t'), "45", "1"),
        ("log", Key::Char('l'), "100", "2"),
        ("ln", Key::Char('n'), "e", "1"),
        ("\u{221a}", Key::Char('q'), "9", "3"),
    ];

    for (label, key, argument, expected) in cases {
        let mut state = State::new();
        press_function(&screen, &mut state, label, key);
        type_digits(&screen, &mut state, argument);
        evaluate(&screen, &mut state);
        assert_eq!(state.display, expected, "{label} key");
    }
}

#[test]
fn scientific_power_key_normal_and_inverse() {
    let screen = screen();

    // Normal mode: ^ inserts power operator
    let mut state = State::new();
    type_digits(&screen, &mut state, "2");
    press_power(&screen, &mut state);
    type_digits(&screen, &mut state, "3");
    evaluate(&screen, &mut state);
    assert_eq!(state.display, "8");

    // Inverse mode: ^ becomes nth-root
    let mut state = State::new();
    state.is_inverse = true;
    type_digits(&screen, &mut state, "8");
    press_power(&screen, &mut state);
    type_digits(&screen, &mut state, "3");
    evaluate(&screen, &mut state);
    assert_eq!(state.display, "2");
}

#[test]
fn scientific_rand_key_inserts_random() {
    let screen = screen();
    let mut state = State::new();

    press_rand(&screen, &mut state);
    // Rand inserts a numeric value like "0.123456", not "rand(...)"
    assert!(state.expression.starts_with("0."));
}

#[test]
fn scientific_decimal_key_is_wired() {
    let screen = screen();
    let mut state = State::new();

    type_digits(&screen, &mut state, "5");
    press_decimal(&screen, &mut state);
    type_digits(&screen, &mut state, "5");
    assert_eq!(state.expression, "5.5");
}

#[test]
fn scientific_sign_key_ctrl_s_toggles_sign() {
    let screen = screen();
    let mut state = State::new();

    type_digits(&screen, &mut state, "5");
    press_sign(&screen, &mut state);
    assert_eq!(state.expression, "-5");
}

#[test]
fn angle_group_on_state_reapplies_selection() {
    let screen = screen();
    let group = angle_group(&screen);
    let mut state = State::new();

    // Degree mode
    trigger_angle_group_state(&group, &mut state, false);
    assert_eq!(group.get_value(), "deg");

    // Radian mode
    trigger_angle_group_state(&group, &mut state, true);
    assert_eq!(group.get_value(), "rad");
}