//! Copies reported apart: which were reached, how far each got, where they differ. Reaching one copy says nothing of the others.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplicasReport {
    pub reached: Vec<String>,
    pub unreached: Vec<String>,
    pub watermarks: Vec<(String, u64)>,
    pub divergent_positions: Vec<u64>,
}
