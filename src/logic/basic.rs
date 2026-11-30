use crate::state::{ClearMode, State, Token};

const MAX_DISPLAY_CHARS: usize = 24;
const SNAP_THRESHOLD: f64 = 1e-10;

fn format_number(n: f64) -> String {
    if n.is_nan() || n.is_infinite() {
        return "Error".into();
    }
    if n.fract().abs() < SNAP_THRESHOLD {
        return format!("{:.0}", n);
    }
    let s = format!("{:.10}", n).trim_end_matches('0').to_string();
    if s.ends_with('.') {
        s.trim_end_matches('.').to_string()
    } else {
        s
    }
}

fn last_number(formula: &[Token]) -> Option<f64> {
    formula.iter().rev().find_map(|t| match t {
        Token::Number(n) => Some(*n),
        _ => None,
    })
}

fn has_pending_op(formula: &[Token]) -> bool {
    formula.iter().any(|t| matches!(t, Token::Op(_)))
}

fn apply_op(lhs: f64, op: char, rhs: f64) -> Option<f64> {
    match op {
        '+' => Some(lhs + rhs),
        '-' => Some(lhs - rhs),
        '*' => Some(lhs * rhs),
        '/' => {
            if rhs == 0.0 {
                None
            } else {
                Some(lhs / rhs)
            }
        }
        '%' => Some(lhs % rhs),
        _ => None,
    }
}

/// The last operator in the formula and the number that follows it, used to
/// repeat the operation when `=` is pressed again.
fn last_op_and_rhs(formula: &[Token]) -> Option<(char, f64)> {
    let op_idx = formula.iter().rposition(|t| matches!(t, Token::Op(_)))?;
    let op = match formula[op_idx] {
        Token::Op(c) => c,
        _ => unreachable!(),
    };
    let rhs = formula[op_idx + 1..].iter().find_map(|t| match t {
        Token::Number(n) => Some(*n),
        _ => None,
    })?;
    Some((op, rhs))
}

fn eval_formula(formula: &[Token]) -> Option<f64> {
    if formula.is_empty() {
        return None;
    }
    let mut nums = Vec::new();
    let mut ops = Vec::new();
    for t in formula {
        match t {
            Token::Number(n) => nums.push(*n),
            Token::Op(op) => ops.push(*op),
        }
    }
    if nums.is_empty() {
        return None;
    }
    // A trailing operator (e.g. `1 %`) leaves more ops than numbers; bail out
    // gracefully instead of indexing past the end of `nums`.
    if ops.len() >= nums.len() {
        return None;
    }
    let mut result = nums[0];
    for (i, op) in ops.iter().enumerate() {
        result = apply_op(result, *op, nums[i + 1])?;
    }
    Some(result)
}

fn round(n: f64) -> f64 {
    if n.abs() < SNAP_THRESHOLD { 0.0 } else { n }
}

fn commit_current(state: &mut State) {
    if !state.current.is_empty() {
        if let Ok(n) = state.current.parse::<f64>() {
            state.formula.push(Token::Number(n));
            state.current.clear();
        }
    }
}

// Clear
pub fn handle_clear(state: &mut State, all: bool) {
    if all || state.clear_mode == ClearMode::All {
        state.display = "0".into();
        state.current.clear();
        state.formula.clear();
        state.repeat_op = None;
        state.repeat_rhs = None;
        state.just_evaluated = false;
        state.clear_mode = ClearMode::All;
    } else {
        state.current.clear();
        state.display = "0".into();
        state.clear_mode = ClearMode::All;
    }
}

// Plus / Minus
pub fn handle_plus_minus(state: &mut State) {
    let target = if state.current.is_empty() {
        &mut state.display
    } else {
        &mut state.current
    };

    if let Ok(n) = target.parse::<f64>() {
        if n != 0.0 {
            let v = -n;
            *target = format_number(v);
            state.display = target.clone();
        }
    }
}

// Percentage
pub fn handle_percentage(state: &mut State) {
    let curr = state
        .current
        .parse::<f64>()
        .unwrap_or_else(|_| state.display.parse().unwrap_or(0.0));

    let base = last_number(&state.formula).unwrap_or(0.0);

    let result = if has_pending_op(&state.formula) {
        base * curr / 100.0
    } else {
        curr / 100.0
    };

    state.current = format_number(result);
    state.display = state.current.clone();
}

// Operator
pub fn handle_operator(state: &mut State, op: char) {
    commit_current(state);

    if let Some(res) = eval_formula(&state.formula) {
        let rounded = round(res);
        state.display = format_number(rounded);
        state.formula = vec![Token::Number(rounded)];
    }

    if let Some(Token::Op(_)) = state.formula.last() {
        state.formula.pop();
    }

    state.formula.push(Token::Op(op));
    state.just_evaluated = false;
    state.repeat_op = None;
    state.repeat_rhs = None;
    state.clear_mode = ClearMode::All;
}

// Equals
pub fn handle_equals(state: &mut State) {
    commit_current(state);

    let has_op = state.formula.iter().any(|t| matches!(t, Token::Op(_)));

    if has_op {
        if let Some(res) = eval_formula(&state.formula) {
            if let Some((op, rhs)) = last_op_and_rhs(&state.formula) {
                state.repeat_op = Some(op);
                state.repeat_rhs = Some(rhs);
            }
            let rounded = round(res);
            state.display = format_number(rounded);
            state.formula = vec![Token::Number(rounded)];
        } else if !state.formula.is_empty() {
            state.display = "Error".into();
        }
    } else if let (Some(op), Some(rhs)) = (state.repeat_op, state.repeat_rhs) {
        // Repeated `=`: apply the last operation to the current result.
        let lhs = state.display.parse::<f64>().unwrap_or(0.0);
        if let Some(res) = apply_op(lhs, op, rhs) {
            let rounded = round(res);
            state.display = format_number(rounded);
            state.formula = vec![Token::Number(rounded)];
        }
    } else if let Some(res) = eval_formula(&state.formula) {
        let rounded = round(res);
        state.display = format_number(rounded);
        state.formula = vec![Token::Number(rounded)];
    }

    state.current.clear();
    state.just_evaluated = true;
    state.clear_mode = ClearMode::All;
}

// Number
pub fn handle_number(state: &mut State, c: char) {
    if state.just_evaluated {
        state.display = "0".into();
        state.current.clear();
        state.formula.clear();
        state.just_evaluated = false;
    }

    if state.current.len() >= MAX_DISPLAY_CHARS {
        return;
    }

    if c == '0' && state.current == "0" {
        return;
    }

    state.current.push(c);
    state.display = state.current.clone();
    state.clear_mode = ClearMode::Entry;
}

// Dot
pub fn handle_dot(state: &mut State) {
    if state.just_evaluated {
        state.display = "0".into();
        state.current.clear();
        state.formula.clear();
        state.just_evaluated = false;
    }

    if state.current.is_empty() {
        state.current = "0".into();
    }

    if state.current.len() >= MAX_DISPLAY_CHARS {
        return;
    }

    if !state.current.contains('.') {
        state.current.push('.');
        state.display = state.current.clone();
    }

    state.clear_mode = ClearMode::Entry;
}
