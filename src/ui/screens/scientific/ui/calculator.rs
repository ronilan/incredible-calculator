use crate::state::State;
use incredible::*;
use incredible_elements::Rectangle;

use crate::ui::screens::scientific::ui::{
    build_add, build_angle_buttons, build_ans_button, build_clear_all, build_clear_entry,
    build_decimal_button, build_delete_button, build_divide, build_e, build_ee, build_equals_button,
    build_factorial, build_inv_button, build_multiply, build_num_button, build_paren_close,
    build_paren_open, build_percent_button, build_pi, build_power, build_rand_button,
    build_reciprocal_button, build_sign_button, build_sin, build_sqrt, build_subtract,
    build_tan, build_cos, build_log, build_ln, display, title,
};

/// The scientific calculator's exact grid size. The native window is sized to
/// match it, so the calculator fills the window without spare rows or columns.
pub(crate) const WIDTH: usize = 72;
pub(crate) const HEIGHT: usize = 20;

// Keypad grid. Buttons are built unpositioned by `buttons` and placed here,
// so all layout lives in one file.
const COLUMN_X: isize = 0;
const COLUMN_STEP: isize = 9;
const ROW_Y: isize = 5;
const ROW_STEP: isize = 3;

// Column that holds the first digit (7, 4, 1).
const NUMBER_COLUMN: isize = 4;
// Row that holds the first digit row (7, 8, 9).
const NUMBER_ROW: isize = 1;

/// Builds the scientific calculator. Unpositioned; the screen centers it.
pub(crate) fn build() -> Rectangle<State> {
    let calculator = Rectangle::new();
    // As large as the content, so the background is centered with it:
    // title (1 row) + display (4 rows) + five button rows (3 rows each).
    calculator.width(WIDTH).height(HEIGHT);

    calculator.add(title::build());
    calculator.add(display::build());

    // Left column: the angle-mode pair and the extra values.
    let angle = build_angle_buttons();
    angle.x(COLUMN_X).y(ROW_Y);
    calculator.add(angle);

    let inverse = build_inv_button();
    inverse.x(COLUMN_X).y(ROW_Y + 2 * ROW_STEP);
    calculator.add(inverse);

    let rand = build_rand_button();
    rand.x(COLUMN_X).y(ROW_Y + 3 * ROW_STEP);
    calculator.add(rand);

    let ans = build_ans_button();
    ans.x(COLUMN_X).y(ROW_Y + 4 * ROW_STEP);
    calculator.add(ans);

    // Row 1: parens, percent, delete, clear pair, divide.
    let open = build_paren_open();
    open.x(COLUMN_X + COLUMN_STEP).y(ROW_Y);
    calculator.add(open);

    let close = build_paren_close();
    close.x(COLUMN_X + 2 * COLUMN_STEP).y(ROW_Y);
    calculator.add(close);

    let percentage = build_percent_button();
    percentage.x(COLUMN_X + 3 * COLUMN_STEP).y(ROW_Y);
    calculator.add(percentage);

    let delete = build_delete_button();
    delete.x(COLUMN_X + 4 * COLUMN_STEP).y(ROW_Y);
    calculator.add(delete);

    let clear_all = build_clear_all();
    clear_all.x(COLUMN_X + 5 * COLUMN_STEP).y(ROW_Y);
    calculator.add(clear_all);

    let clear_entry = build_clear_entry();
    clear_entry.x(COLUMN_X + 6 * COLUMN_STEP).y(ROW_Y);
    calculator.add(clear_entry);

    let divide = build_divide();
    divide.x(COLUMN_X + 7 * COLUMN_STEP).y(ROW_Y);
    calculator.add(divide);

    // Row 2: factorial, sin, ln.
    let factorial = build_factorial();
    factorial.x(COLUMN_X + COLUMN_STEP).y(ROW_Y + ROW_STEP);
    calculator.add(factorial);

    let sin = build_sin();
    sin.x(COLUMN_X + 2 * COLUMN_STEP).y(ROW_Y + ROW_STEP);
    calculator.add(sin);

    let ln = build_ln();
    ln.x(COLUMN_X + 3 * COLUMN_STEP).y(ROW_Y + ROW_STEP);
    calculator.add(ln);

    let multiply = build_multiply();
    multiply.x(COLUMN_X + 7 * COLUMN_STEP).y(ROW_Y + ROW_STEP);
    calculator.add(multiply);

    // Row 3: pi, cos, log.
    let pi = build_pi();
    pi.x(COLUMN_X + COLUMN_STEP).y(ROW_Y + 2 * ROW_STEP);
    calculator.add(pi);

    let cos = build_cos();
    cos.x(COLUMN_X + 2 * COLUMN_STEP).y(ROW_Y + 2 * ROW_STEP);
    calculator.add(cos);

    let log = build_log();
    log.x(COLUMN_X + 3 * COLUMN_STEP).y(ROW_Y + 2 * ROW_STEP);
    calculator.add(log);

    let subtract = build_subtract();
    subtract
        .x(COLUMN_X + 7 * COLUMN_STEP)
        .y(ROW_Y + 2 * ROW_STEP);
    calculator.add(subtract);

    // Number rows (7-9, 4-6, 1-3)
    let number_rows = [["7", "8", "9"], ["4", "5", "6"], ["1", "2", "3"]];
    for (row, digits) in number_rows.iter().enumerate() {
        for (column, text) in digits.iter().enumerate() {
            let button = build_num_button();
            let val = text.chars().next().unwrap();
            button
                .text(text)
                .key_combination(Some(KeyCombination::new(Key::Char(val), &[])))
                .x(COLUMN_X + (NUMBER_COLUMN + column as isize) * COLUMN_STEP)
                .y(ROW_Y + (NUMBER_ROW + row as isize) * ROW_STEP);
            calculator.add(button);
        }
    }

    // Row 4: e, tan, sqrt, add.
    let e = build_e();
    e.x(COLUMN_X + COLUMN_STEP).y(ROW_Y + 3 * ROW_STEP);
    calculator.add(e);

    let tan = build_tan();
    tan.x(COLUMN_X + 2 * COLUMN_STEP).y(ROW_Y + 3 * ROW_STEP);
    calculator.add(tan);

    let sqrt = build_sqrt();
    sqrt.x(COLUMN_X + 3 * COLUMN_STEP).y(ROW_Y + 3 * ROW_STEP);
    calculator.add(sqrt);

    let add = build_add();
    add.x(COLUMN_X + 7 * COLUMN_STEP).y(ROW_Y + 3 * ROW_STEP);
    calculator.add(add);

    // Row 5: reciprocal, EE, power, sign, zero, decimal, equals.
    let reciprocal = build_reciprocal_button();
    reciprocal.x(COLUMN_X + COLUMN_STEP).y(ROW_Y + 4 * ROW_STEP);
    calculator.add(reciprocal);

    let ee = build_ee();
    ee.x(COLUMN_X + 2 * COLUMN_STEP).y(ROW_Y + 4 * ROW_STEP);
    calculator.add(ee);

    let power = build_power();
    power.x(COLUMN_X + 3 * COLUMN_STEP).y(ROW_Y + 4 * ROW_STEP);
    calculator.add(power);

    let sign = build_sign_button();
    sign.x(COLUMN_X + 4 * COLUMN_STEP).y(ROW_Y + 4 * ROW_STEP);
    calculator.add(sign);

    let zero = build_num_button();
    zero.text("0")
        .key_combination(Some(KeyCombination::new(Key::Char('0'), &[])))
        .x(COLUMN_X + 5 * COLUMN_STEP)
        .y(ROW_Y + 4 * ROW_STEP);
    calculator.add(zero);

    let decimal = build_decimal_button();
    decimal
        .x(COLUMN_X + 6 * COLUMN_STEP)
        .y(ROW_Y + 4 * ROW_STEP);
    calculator.add(decimal);

    let equals = build_equals_button();
    equals.x(COLUMN_X + 7 * COLUMN_STEP).y(ROW_Y + 4 * ROW_STEP);
    calculator.add(equals);

    calculator
}
