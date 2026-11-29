/// Screen selector for the active calculator. Owned by the UI layer per
/// the app-structure rules; re-exported for backend consumers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CalcMode {
    Basic,
    Scientific,
}
