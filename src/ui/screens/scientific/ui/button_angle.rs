use incredible::*;
use incredible_elements::{FancyButton, FancyButtonGroup};
use incredible_helpers_layout::Direction;

use crate::logic::scientific;
use crate::state::State;

use crate::ui::screens::scientific::ui::util::BTN_WIDTH;

/// `Deg` and `Rad` are a radio pair: `FancyButtonGroup` keeps exactly one of
/// them pressed, and clicking either one selects that angle mode.
/// Unpositioned; the calculator places the group.
pub(crate) fn build_angle_buttons() -> FancyButtonGroup<State> {
    let group = FancyButtonGroup::default();
    group
        .allow_unselect(false)
        .key_combination(None)
        .prev_combination(None)
        .next_combination(None)
        .add_item("Deg", "deg")
        .add_item("Rad", "rad");

    // The group styles its children itself; use the calculator's extra-key
    // style and the keypad's fixed width instead.
    for button in group.elements().cot::<FancyButton<State>>() {
        button.width(BTN_WIDTH).style_handle("AdditionalButton");
    }
    group.direction(Direction::Down);

    group
        .on_mouse(|el, state, event| {
            if event.mouse == Mouse::Click {
                scientific::set_angle_mode(state, el.get_value() == "rad");
            }
        })
        .on_key(|_el, state, event| {
            if KeyCombination::new(Key::Char('d'), &[]).matches(event) {
                scientific::set_angle_mode(state, !state.is_radian);
            }
        })
        .on_state(|el, state, _ev| {
            // Re-apply on every update: showing the screen and changing the
            // theme both repaint the button shadows, which would otherwise
            // leave both angle buttons looking released.
            let active = if state.is_radian { "rad" } else { "deg" };
            el.value(active);
        });

    group
}
