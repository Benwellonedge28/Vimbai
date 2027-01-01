//! Whether a projection is fresh enough for a read at a cut: its watermark reaches the cut, or trails it by no more than allowed.

pub fn fresh_for(watermark: u64, cut: u64, allowed_lag: u64) -> bool {
    watermark + allowed_lag >= cut
}
