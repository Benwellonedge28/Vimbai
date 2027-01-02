//! Moving from an older route to a newer one needs the differences written down, examples that show them, and a way back.

pub struct Migration {
    pub differences: Vec<String>,
    pub examples: usize,
    pub way_back: bool,
}

impl Migration {
    pub fn ready(&self) -> bool {
        !self.differences.is_empty() && self.examples > 0 && self.way_back
    }
}
