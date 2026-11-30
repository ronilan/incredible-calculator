use incredible_calculator::state::{CalcMode, ClearMode, State};

#[test]
fn default_matches_new() {
    assert_eq!(State::default(), State::new());
}

#[test]
fn a_new_state_starts_on_the_basic_calculator_at_zero() {
    let state = State::new();

    assert_eq!(state.theme_index, 0);
    assert_eq!(state.display, "0");
    assert_eq!(state.expression, "0");
    assert_eq!(state.calc_mode, CalcMode::Basic);
    assert_eq!(state.clear_mode, ClearMode::All);
    assert!(state.current.is_empty());
    assert!(state.formula.is_empty());
    assert_eq!(state.repeat_op, None);
    assert_eq!(state.repeat_rhs, None);
    assert!(!state.just_evaluated);
    assert!(state.history.is_empty());
    assert!(!state.is_radian);
    assert!(!state.is_inverse);
    assert_eq!(state.last_ans, 0.0);
    assert!(!state.should_reset);
}