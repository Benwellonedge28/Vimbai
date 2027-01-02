//! What integrity checks said of the traced entries, by reference. A sound entry does not make the trace sound.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    pub entry: String,
    pub run: String,
    pub passed: bool,
}
