//! The ledger book service: composes the reusable operations above. It duplicates no Book service and records no journal
//! by any side channel.

pub fn operations() -> [&'static str; 4] {
    ["classify", "send", "confirm receipt", "query"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_service_composes_operations() {
        assert!(operations().contains(&"send"));
    }
}
