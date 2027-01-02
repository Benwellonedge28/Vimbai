//! Work done counted at the points it was saved; work tried and not saved is counted apart.

pub struct Progress {
    pub saved: usize,
    pub tried: usize,
}
