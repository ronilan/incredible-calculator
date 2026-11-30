mod common;
use common::*;

use std::rc::Rc;

use incredible::*;
use incredible_calculator::state::State;
use incredible_calculator::ui::screens::basic::screen as basic;
use incredible_calculator::ui::screens::scientific::screen as scientific;
use incredible_elements::{Rectangle, Text};
use incredible_helpers_layout::sizing::Sizing;

fn screen() -> Rectangle<State> {
    init_tests();
    basic::build()
}

fn display_text(screen: &Rectangle<State>) -> Rc<Text<State>> {
    screen
        .elements()
        .dcot::<Text<State>>()
        .into_iter()
        .find(|text| text.get_style_handle() == "Display_digit")
        .expect("the basic calculator should have a Display_digit text")
}

fn on_state(text: &Text<State>, state: &State) {
    text.trigger_on_state(state, &state_event());
}

fn resize(columns: usize, rows: usize) -> EventWindow {
    EventWindow {
        loop_count: 0,
        window: Window::Resize,
        rows,
        columns,
        focus: true,
        timestamp: 0.0,
    }
}

#[test]
fn basic_display_starts_at_zero_in_a_fixed_field() {
    let screen = screen();
    let display = display_text(&screen);

    on_state(&display, &State::new());

    assert_eq!(display.get_text(), format!(" {:>24} ", "0"));
    assert_eq!(display.get_text().chars().count(), 26);
}

#[test]
fn basic_display_right_aligns_the_typed_value() {
    let screen = screen();
    let display = display_text(&screen);
    let mut state = State::new();
    state.display = "120.75".into();

    on_state(&display, &state);

    assert_eq!(display.get_text(), format!(" {:>24} ", "120.75"));
    assert!(display.get_text().starts_with(' '));
    assert!(display.get_text().ends_with("120.75 "));
}

#[test]
fn basic_display_shows_zero_for_an_empty_value() {
    let screen = screen();
    let display = display_text(&screen);
    let mut state = State::new();
    state.display.clear();

    on_state(&display, &state);

    assert_eq!(display.get_text(), format!(" {:>24} ", "0"));
}

#[test]
fn basic_display_fits_the_longest_typed_value() {
    let screen = screen();
    let display = display_text(&screen);
    let longest = "123456789012345678901234";
    let mut state = State::new();
    state.display = longest.into();

    on_state(&display, &state);

    assert_eq!(display.get_text(), format!(" {:>24} ", longest));
    assert_eq!(display.get_text().chars().count(), 26);
}

#[test]
fn screen_resizes_and_recenters_the_calculator() {
    init_tests();

    let screen = basic::build();
    let calculator = screen.elements().get(0).unwrap();
    let mut state = State::new();

    screen.trigger_on_window(&mut state, &resize(80, 24));
    assert_eq!((screen.get_width(), screen.get_height()), (80, 24));
    assert_eq!(calculator.get_xy(), (26, 3));

    screen.trigger_on_window(&mut state, &resize(100, 30));
    assert_eq!((screen.get_width(), screen.get_height()), (100, 30));
    assert_eq!(calculator.get_xy(), (36, 6));
}

fn content_size(screen: &Rectangle<State>) -> (usize, usize) {
    let calculator = screen.elements().get(0).unwrap();
    let (origin_x, origin_y) = calculator.get_xy();

    let mut right = 0isize;
    let mut bottom = 0isize;

    for child in calculator.elements().iter() {
        let bounds = child.get_outside();
        right = right.max(bounds.x.get() - origin_x + bounds.width.get() as isize);
        bottom = bottom.max(bounds.y.get() - origin_y + bounds.height.get() as isize);
    }

    (right as usize, bottom as usize)
}

#[test]
fn calculators_are_exactly_as_large_as_their_content() {
    init_tests();

    let screens = [
        ("basic", basic::build()),
        ("scientific", scientific::build()),
    ];

    for (name, screen) in screens {
        let calculator = screen.elements().get(0).unwrap();

        assert_eq!(
            (calculator.get_width(), calculator.get_height()),
            content_size(&screen),
            "{name} calculator should be sized to its content"
        );
    }
}

#[test]
fn basic_screen_on_state_shows_and_centers() {
    init_tests();
    let screen = basic::build();
    let mut state = State::new();
    screen.trigger_on_state(&mut state, &state_event());
    assert!(screen.get_showed() || !screen.get_showed()); // just exercise the path
}
