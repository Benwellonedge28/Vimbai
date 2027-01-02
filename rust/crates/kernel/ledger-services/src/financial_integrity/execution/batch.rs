//! Runs grouped together only when they read the same Book at the same cut; the rest are named with why they were left out.

use crate::financial_integrity::request::IntegrityRequest;

pub fn batch(requests: &[IntegrityRequest]) -> (Vec<&IntegrityRequest>, Vec<(usize, String)>) {
    let Some(first) = requests.first() else {
        return (Vec::new(), Vec::new());
    };
    let mut kept = Vec::new();
    let mut left = Vec::new();
    for (at, request) in requests.iter().enumerate() {
        if request.scope.book == first.scope.book && request.cut == first.cut {
            kept.push(request);
        } else {
            left.push((at, "it reads another Book or another cut".to_owned()));
        }
    }
    (kept, left)
}
