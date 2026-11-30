use incredible_calculator::logic::scientific::{
    calculate, handle_clear_all, handle_clear_entry, handle_delete, handle_number, input_ans,
    input_func, input_op, input_paren, input_sign,
};
use incredible_calculator::state::{ClearMode, State};

#[test]
fn delete_removes_one_character() {
    let mut state = State::new();

    handle_number(&mut state, '1');
    handle_number(&mut state, '2');
    assert_eq!(state.display, "12");

    handle_delete(&mut state);
    assert_eq!(state.display, "1");

    handle_delete(&mut state);
    assert_eq!(state.display, "0");
}

#[test]
fn delete_skips_the_spaces_around_operators() {
    let mut state = State::new();

    handle_number(&mut state, '1');
    handle_number(&mut state, '2');
    input_op(&mut state, "+");
    handle_number(&mut state, '3');

    // One press removes the visible digit, not a stored space.
    handle_delete(&mut state);
    assert_eq!(state.display, "12 +");

    // The next press removes the visible operator (and its spaces).
    handle_delete(&mut state);
    assert_eq!(state.display, "12");
}

#[test]
fn clear_entry_clears_only_the_current_value() {
    let mut state = State::new();

    handle_number(&mut state, '1');
    handle_number(&mut state, '2');
    handle_clear_entry(&mut state);
    assert_eq!(state.display, "0");

    handle_number(&mut state, '1');
    handle_number(&mut state, '2');
    input_op(&mut state, "+");
    handle_number(&mut state, '3');
    handle_number(&mut state, '4');
    handle_clear_entry(&mut state);
    assert_eq!(state.display, "12 + 0");
}

#[test]
fn clear_entry_does_nothing_after_an_operator() {
    let mut state = State::new();

    handle_number(&mut state, '1');
    handle_number(&mut state, '2');
    input_op(&mut state, "+");

    let expression = state.expression.clone();
    let history = state.history.clone();

    handle_clear_entry(&mut state);

    assert_eq!(state.expression, expression);
    assert_eq!(state.history, history);
}

#[test]
fn clear_entry_after_equals_zeroes_the_result_but_keeps_the_answer() {
    let mut state = State::new();

    handle_number(&mut state, '2');
    input_op(&mut state, "+");
    handle_number(&mut state, '3');
    calculate(&mut state);
    assert_eq!(state.display, "5");

    handle_clear_entry(&mut state);
    assert_eq!(state.display, "0");
    assert_eq!(state.last_ans, 5.0);
}

#[test]
fn clear_all_resets_the_answer() {
    let mut state = State::new();

    handle_number(&mut state, '2');
    input_op(&mut state, "+");
    handle_number(&mut state, '3');
    calculate(&mut state);
    assert_eq!(state.last_ans, 5.0);

    handle_clear_all(&mut state);
    assert_eq!(state.display, "0");
    assert_eq!(state.expression, "0");
    assert_eq!(state.history, "");
    assert_eq!(state.last_ans, 0.0);

    // `Ans` now refers to the fresh value.
    handle_number(&mut state, '7');
    assert_eq!(state.history, "Ans = 0");
}

#[test]
fn delete_leaves_a_fresh_result_alone() {
    let mut state = State::new();

    handle_number(&mut state, '2');
    input_op(&mut state, "+");
    handle_number(&mut state, '3');
    calculate(&mut state);

    handle_delete(&mut state);
    assert_eq!(state.display, "5");
    assert_eq!(state.last_ans, 5.0);
}

#[test]
fn delete_removes_a_function_name_with_its_parenthesis() {
    let mut state = State::new();

    input_func(&mut state, "cos");
    assert_eq!(state.expression, "cos(");

    // The whole call opener goes, so no bare `cos` is left on the display.
    handle_delete(&mut state);
    assert_eq!(state.display, "0");
}

#[test]
fn delete_removes_a_function_call_after_a_value() {
    let mut state = State::new();

    handle_number(&mut state, '1');
    handle_number(&mut state, '2');
    input_op(&mut state, "+");
    input_func(&mut state, "sin");
    assert_eq!(state.expression, "12 + sin(");

    handle_delete(&mut state);
    assert_eq!(state.display, "12 +");
}

#[test]
fn delete_removes_the_longer_inverse_name() {
    let mut state = State::new();
    state.is_inverse = true;

    input_func(&mut state, "sin");
    assert_eq!(state.expression, "asin(");

    handle_delete(&mut state);
    assert_eq!(state.display, "0");
}

#[test]
fn delete_removes_the_root_sign_with_its_parenthesis() {
    let mut state = State::new();

    input_func(&mut state, "sqrt");
    assert_eq!(state.expression, "√(");

    handle_delete(&mut state);
    assert_eq!(state.display, "0");
}

#[test]
fn delete_leaves_a_plain_parenthesis_alone() {
    let mut state = State::new();

    handle_number(&mut state, '1');
    handle_number(&mut state, '2');
    input_op(&mut state, "+");
    input_paren(&mut state, '(');
    assert_eq!(state.expression, "12 + (");

    handle_delete(&mut state);
    assert_eq!(state.display, "12 +");
}

#[test]
fn delete_removes_ans_as_one_word() {
    let mut state = State::new();

    input_ans(&mut state);
    assert_eq!(state.expression, "Ans");

    handle_delete(&mut state);
    assert_eq!(state.display, "0");
}

#[test]
fn delete_removes_ans_after_a_value() {
    let mut state = State::new();

    handle_number(&mut state, '6');
    input_ans(&mut state);
    assert_eq!(state.expression, "6 × Ans");

    handle_delete(&mut state);
    assert_eq!(state.display, "6 ×");
}

#[test]
fn clear_entry_on_error_resets() {
    let mut state = State::new();
    state.expression = "Error".into();
    state.display = "Error".into();
    handle_clear_entry(&mut state);
    assert_eq!(state.expression, "0");
    assert_eq!(state.display, "0");
    assert!(!state.should_reset);
    assert_eq!(state.clear_mode, ClearMode::Entry);
}

#[test]
fn clear_entry_after_equals_clears_result() {
    let mut state = State::new();
    handle_number(&mut state, '2');
    input_op(&mut state, "+");
    handle_number(&mut state, '3');
    calculate(&mut state);
    assert_eq!(state.display, "5");
    handle_clear_entry(&mut state);
    assert_eq!(state.expression, "0");
    assert_eq!(state.display, "0");
    assert!(!state.should_reset);
}

#[test]
fn clear_entry_with_no_value_does_nothing() {
    let mut state = State::new();
    handle_number(&mut state, '1');
    input_op(&mut state, "+");
    // expression ends in operator, no value to clear
    handle_clear_entry(&mut state);
    assert_eq!(state.expression, "1 + ");
}

#[test]
fn delete_on_error_resets() {
    let mut state = State::new();
    state.expression = "Error".into();
    state.display = "Error".into();
    handle_delete(&mut state);
    assert_eq!(state.expression, "0");
    assert_eq!(state.display, "0");
    assert!(!state.should_reset);
}

#[test]
fn delete_on_result_does_nothing() {
    let mut state = State::new();
    handle_number(&mut state, '2');
    input_op(&mut state, "+");
    handle_number(&mut state, '3');
    calculate(&mut state);
    assert_eq!(state.display, "5");
    let before = state.expression.clone();
    handle_delete(&mut state);
    assert_eq!(state.expression, before);
}

#[test]
fn delete_removes_ans_as_one_token() {
    let mut state = State::new();
    state.expression = "Ans + 1".into();
    handle_delete(&mut state);
    // Ans removed as a unit
    assert_eq!(state.expression.trim(), "Ans +");
}

#[test]
fn delete_removes_open_parenthesis_with_its_name() {
    let mut state = State::new();
    state.expression = "sin(".into();
    handle_delete(&mut state);
    assert_eq!(state.expression, "0");
}

#[test]
fn delete_on_empty_does_nothing() {
    let mut state = State::new();
    state.expression = "0".into();
    handle_delete(&mut state);
    assert_eq!(state.expression, "0");
}

#[test]
fn input_op_on_error_resets() {
    let mut state = State::new();
    state.expression = "Error".into();
    input_op(&mut state, "+");
    assert_eq!(state.expression, "0 + ");
}

#[test]
fn input_ans_on_error_resets() {
    let mut state = State::new();
    state.expression = "Error".into();
    input_ans(&mut state);
    assert_eq!(state.expression, "Ans");
}

#[test]
fn input_sign_on_error_does_nothing() {
    let mut state = State::new();
    state.expression = "Error".into();
    input_sign(&mut state);
    assert_eq!(state.expression, "Error");
}

#[test]
fn input_sign_on_zero_does_nothing() {
    let mut state = State::new();
    state.expression = "0".into();
    input_sign(&mut state);
    assert_eq!(state.expression, "0");
}

#[test]
fn calculate_on_invalid_expression_returns_error() {
    let mut state = State::new();
    state.expression = "1 +".into();
    calculate(&mut state);
    assert_eq!(state.display, "Error");
    assert_eq!(state.expression, "Error");
}

#[test]
fn calculate_on_division_by_zero_returns_error() {
    let mut state = State::new();
    state.expression = "1 / 0".into();
    calculate(&mut state);
    assert_eq!(state.display, "Error");
}
