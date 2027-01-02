//! A record is final when its authoritative owner says it is durable. A copy receiving it is not finality.

pub fn final_by(owner_confirms: Option<bool>) -> Option<bool> {
    owner_confirms
}
