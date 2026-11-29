use incredible::*;
use incredible_elements::FancyButton;

use crate::logic::scientific;
use crate::state::State;

use crate::ui::screens::scientific::ui::util::BTN_WIDTH;

/// Unpositioned; the calculator places it.
pub(crate) fn build_sqrt() -> FancyButton<State> {
    let button = FancyButton::default();
    button
        .text("√")
        .width(BTN_WIDTH)
        .style_handle("ScientificButton")
        .key_combination(Some(KeyCombination::new(Key::Char('q'), &[])));
    let normal = "√".to_string();
    let inverse = "x²".to_string();
    button
        .on_key(move |el, state, event| {
            let stored = el.internal_state.key_combination.borrow().clone();
            if let Some(stored) = stored {
                if stored.matches(event) {
                    scientific::input_func(state, "sqrt");
                }
            }
        })
        .on_mouse(move |_el, state, event| {
            if event.mouse == Mouse::Click {
                scientific::input_func(state, "sqrt");
            }
        })
        .on_state(move |el, state, _ev| {
            el.text(if state.is_inverse { &inverse } else { &normal });
        });
    button
}
