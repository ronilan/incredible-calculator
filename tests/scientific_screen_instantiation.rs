mod common;
use common::*;

use incredible::*;
use incredible_calculator::ui::screens::scientific::screen as scientific;

#[test]
fn scientific_screen_builds_a_single_calculator() {
    init_tests();
    let screen = scientific::build();
    assert_eq!(screen.elements().len(), 1);

    let calculator = screen.elements().get(0).unwrap();
    assert_eq!((calculator.get_width(), calculator.get_height()), (72, 20));
}