mod common;
use common::*;

use incredible::*;
use incredible_calculator::state::{CalcMode, State};
use incredible_calculator::ui::screens::scientific::screen as scientific;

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
fn scientific_screen_resizes_and_recenters_the_calculator() {
    init_tests();

    let screen = scientific::build();
    let calculator = screen.elements().get(0).unwrap();
    let mut state = State::new();

    screen.trigger_on_window(&mut state, &resize(80, 24));
    assert_eq!((screen.get_width(), screen.get_height()), (80, 24));
    assert_eq!(calculator.get_xy(), (4, 2));

    screen.trigger_on_window(&mut state, &resize(100, 30));
    assert_eq!((screen.get_width(), screen.get_height()), (100, 30));
    assert_eq!(calculator.get_xy(), (14, 5));
}
#[test]
fn scientific_screen_on_state_and_paste() {
    init_tests();
    let screen = scientific::build();
    let mut state = State::new();
    state.calc_mode = CalcMode::Scientific;

    // on_state with loop_count=0
    screen.trigger_on_state(&mut state, &state_event());

    // Paste through on_window
}
