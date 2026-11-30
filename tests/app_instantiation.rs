mod common;
use common::*;

use incredible_calculator::ui::app;

#[test]
fn app_builds_without_panicking() {
    init_tests();
    let _app = app::build();
}