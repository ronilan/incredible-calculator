//! Instantiation tests for every public builder function.
//! One test per `build_*`/`build` function, asserting the constructor runs
//! without panicking and (for element trees) produces the expected shape.
//!
//! See `conventions/test_rules.md` — "Write an instantiation test per builder".

mod common;
use common::*;

use incredible::*;
use incredible_calculator::ui::app;
use incredible_calculator::ui::screens::basic::screen as basic_screen;
use incredible_calculator::ui::screens::basic::{
    calculator as basic_calculator,
    display as basic_display,
    title as basic_title,
    button_clear,
    button_digit,
    button_dot,
    button_equals,
    button_operator,
    button_percentage,
    button_sign,
    button_zero,
};
use incredible_calculator::ui::screens::scientific::screen as scientific_screen;
use incredible_calculator::ui::screens::scientific::{
    calculator as scientific_calculator,
    display as scientific_display,
    title as scientific_title,
    button_add,
    button_angle,
    button_ans,
    button_clear_all,
    button_clear_entry,
    button_cos,
    button_decimal,
    button_delete,
    button_divide,
    button_e,
    button_ee,
    button_equals as scientific_equals,
    button_factorial,
    button_inv,
    button_ln,
    button_log,
    button_multiply,
    button_num,
    button_paren_close,
    button_paren_open,
    button_percent,
    button_pi,
    button_power,
    button_rand,
    button_reciprocal,
    button_sign as scientific_sign,
    button_sin,
    button_sqrt,
    button_subtract,
    button_tan,
};

macro_rules! asserts_tree {
    ($el:expr) => {
        assert!($el.elements().len() >= 1, "builder produced an empty element tree");
    };
}

// ---------------- app ----------------

#[test]
fn app_build() {
    init_tests();
    let _app = app::build();
}

// ---------------- basic screen ----------------

#[test]
fn basic_screen_build() {
    init_tests();
    let el = basic_screen::build();
    asserts_tree!(el);
}

#[test]
fn basic_calculator_build() {
    init_tests();
    let el = basic_calculator::build();
    asserts_tree!(el);
    assert_eq!((el.get_width(), el.get_height()), (28, 19));
}

#[test]
fn basic_display_build() {
    init_tests();
    let el = basic_display::build();
    asserts_tree!(el);
}

#[test]
fn basic_title_build() {
    init_tests();
    let el = basic_title::build();
    asserts_tree!(el);
    assert_eq!((el.get_width(), el.get_height()), (28, 1));
}

// ---------------- basic buttons ----------------

#[test]
fn basic_button_clear_build() {
    init_tests();
    let _ = button_clear::build_clear();
}

#[test]
fn basic_button_digit_build() {
    init_tests();
    let _ = button_digit::build_digit();
}

#[test]
fn basic_button_dot_build() {
    init_tests();
    let _ = button_dot::build_dot();
}

#[test]
fn basic_button_equals_build() {
    init_tests();
    let _ = button_equals::build_equals();
}

#[test]
fn basic_button_operator_build() {
    init_tests();
    let _ = button_operator::build_operator();
}

#[test]
fn basic_button_percentage_build() {
    init_tests();
    let _ = button_percentage::build_percentage();
}

#[test]
fn basic_button_sign_build() {
    init_tests();
    let _ = button_sign::build_sign();
}

#[test]
fn basic_button_zero_build() {
    init_tests();
    let _ = button_zero::build_zero();
}

// ---------------- scientific screen ----------------

#[test]
fn scientific_screen_build() {
    init_tests();
    let el = scientific_screen::build();
    asserts_tree!(el);
}

#[test]
fn scientific_calculator_build() {
    init_tests();
    let el = scientific_calculator::build();
    asserts_tree!(el);
    assert_eq!((el.get_width(), el.get_height()), (72, 20));
}

#[test]
fn scientific_display_build() {
    init_tests();
    let el = scientific_display::build();
    asserts_tree!(el);
}

#[test]
fn scientific_title_build() {
    init_tests();
    let el = scientific_title::build();
    asserts_tree!(el);
    assert_eq!((el.get_width(), el.get_height()), (72, 1));
}

// ---------------- scientific buttons ----------------

#[test]
fn scientific_button_add_build() {
    init_tests();
    let _ = button_add::build_add();
}

#[test]
fn scientific_button_angle_buttons_build() {
    init_tests();
    let _ = button_angle::build_angle_buttons();
}

#[test]
fn scientific_button_ans_button_build() {
    init_tests();
    let _ = button_ans::build_ans_button();
}

#[test]
fn scientific_button_clear_all_build() {
    init_tests();
    let _ = button_clear_all::build_clear_all();
}

#[test]
fn scientific_button_clear_entry_build() {
    init_tests();
    let _ = button_clear_entry::build_clear_entry();
}

#[test]
fn scientific_button_cos_build() {
    init_tests();
    let _ = button_cos::build_cos();
}

#[test]
fn scientific_button_decimal_button_build() {
    init_tests();
    let _ = button_decimal::build_decimal_button();
}

#[test]
fn scientific_button_delete_button_build() {
    init_tests();
    let _ = button_delete::build_delete_button();
}

#[test]
fn scientific_button_divide_build() {
    init_tests();
    let _ = button_divide::build_divide();
}

#[test]
fn scientific_button_e_build() {
    init_tests();
    let _ = button_e::build_e();
}

#[test]
fn scientific_button_ee_build() {
    init_tests();
    let _ = button_ee::build_ee();
}

#[test]
fn scientific_button_equals_button_build() {
    init_tests();
    let _ = scientific_equals::build_equals_button();
}

#[test]
fn scientific_button_factorial_build() {
    init_tests();
    let _ = button_factorial::build_factorial();
}

#[test]
fn scientific_button_inv_button_build() {
    init_tests();
    let _ = button_inv::build_inv_button();
}

#[test]
fn scientific_button_ln_build() {
    init_tests();
    let _ = button_ln::build_ln();
}

#[test]
fn scientific_button_log_build() {
    init_tests();
    let _ = button_log::build_log();
}

#[test]
fn scientific_button_multiply_build() {
    init_tests();
    let _ = button_multiply::build_multiply();
}

#[test]
fn scientific_button_num_button_build() {
    init_tests();
    let _ = button_num::build_num_button();
}

#[test]
fn scientific_button_paren_close_build() {
    init_tests();
    let _ = button_paren_close::build_paren_close();
}

#[test]
fn scientific_button_paren_open_build() {
    init_tests();
    let _ = button_paren_open::build_paren_open();
}

#[test]
fn scientific_button_percent_button_build() {
    init_tests();
    let _ = button_percent::build_percent_button();
}

#[test]
fn scientific_button_pi_build() {
    init_tests();
    let _ = button_pi::build_pi();
}

#[test]
fn scientific_button_power_build() {
    init_tests();
    let _ = button_power::build_power();
}

#[test]
fn scientific_button_rand_button_build() {
    init_tests();
    let _ = button_rand::build_rand_button();
}

#[test]
fn scientific_button_reciprocal_button_build() {
    init_tests();
    let _ = button_reciprocal::build_reciprocal_button();
}

#[test]
fn scientific_button_sign_button_build() {
    init_tests();
    let _ = scientific_sign::build_sign_button();
}

#[test]
fn scientific_button_sin_build() {
    init_tests();
    let _ = button_sin::build_sin();
}

#[test]
fn scientific_button_sqrt_build() {
    init_tests();
    let _ = button_sqrt::build_sqrt();
}

#[test]
fn scientific_button_subtract_build() {
    init_tests();
    let _ = button_subtract::build_subtract();
}

#[test]
fn scientific_button_tan_build() {
    init_tests();
    let _ = button_tan::build_tan();
}
