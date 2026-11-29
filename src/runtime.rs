use crate::{platform, state::State, ui::app};

pub(crate) fn run() -> incredible::tui::DeferredValue<State> {
    platform::init();

    app::build().run(app::boot())
}
