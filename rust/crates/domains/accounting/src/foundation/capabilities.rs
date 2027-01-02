//! Capabilities: the contracts registered and whether each is actually ready, reported separately. Supporting a contract's
//! name is not evidence that it is implemented.

pub struct Capability<'a> {
    pub contract: &'a str,
    pub ready: bool,
}

pub fn ready<'a>(capabilities: &'a [Capability<'a>]) -> Vec<&'a str> {
    capabilities
        .iter()
        .filter(|capability| capability.ready)
        .map(|capability| capability.contract)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registered_is_not_ready() {
        let capabilities = [
            Capability {
                contract: "revenue",
                ready: true,
            },
            Capability {
                contract: "leases",
                ready: false,
            },
        ];
        assert_eq!(ready(&capabilities), vec!["revenue"]);
    }
}
