mod common;
use common::*;

use incredible_calculator::ui::themes;

#[test]
fn all_themes_apply() {
    init_tests();
    for i in 0..=3u8 {
        themes::apply(i);
    }
}
