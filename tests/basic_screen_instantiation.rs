mod common;
use common::*;

use incredible::*;
use incredible_calculator::ui::screens::basic::screen as basic;

#[test]
fn basic_screen_builds_a_single_calculator() {
    init_tests();
    let screen = basic::build();
    assert_eq!(screen.elements().len(), 1);

    let calculator = screen.elements().get(0).unwrap();
    assert_eq!((calculator.get_width(), calculator.get_height()), (28, 19));
}