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
        let rhs = nums[i + 1];
        result = match op {
            '+' => result + rhs,
            '-' => result - rhs,
            '*' => result * rhs,
            '/' => {
                if rhs == 0.0 {
                    return None;
                }
                result / rhs
            }
            '%' => result % rhs,
            _ => return None,
        };
    }
    Some(result)
}

fn round(n: f64) -> f64 {
    if n.abs() < SNAP_THRESHOLD {
        0.0
    } else {
        n
    }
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
}

// Equals
pub fn handle_equals(state: &mut State) {
    commit_current(state);

    let result = eval_formula(&state.formula);
    if let Some(res) = result {
        let rounded = round(res);
        state.display = format_number(rounded);
        state.formula = vec![Token::Number(rounded)];
    } else if !state.formula.is_empty() {
        state.display = "Error".into();
    }

    state.current.clear();
    state.just_evaluated = true;

    if state.formula.len() >= 3 {
        if let (Some(Token::Number(_)), Some(Token::Op(_op))) = (
            state.formula.first(),
            state.formula.get(1),
        ) {
            let mut formula_clone = state.formula.clone();
            formula_clone.drain(..2);
            state.formula = formula_clone;
        }
    }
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

    if !state.current.contains('.') {
        state.current.push('.');
        state.display = state.current.clone();
    }
}