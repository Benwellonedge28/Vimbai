//! Projection rows bound to their generation and watermark at the snapshot's cut.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionAtCut {
    pub generation: u64,
    pub watermark: u64,
    pub cut: u64,
}

impl ProjectionAtCut {
    pub fn current(&self) -> bool {
        self.watermark >= self.cut
    }
}
