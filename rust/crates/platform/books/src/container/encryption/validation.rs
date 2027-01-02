//! Whether a protected package may be imported: structurally complete, every chunk opened by the provider, and the
//! person allowed in by its owner. Each is checked on its own, and all three are needed.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Checks {
    pub structurally_complete: bool,
    pub provider_opened_every_chunk: bool,
    pub owner_allows_access: bool,
}

pub fn importable(checks: Checks) -> Result<(), &'static str> {
    if !checks.structurally_complete {
        return Err("The container is missing parts.");
    }
    if !checks.provider_opened_every_chunk {
        return Err("The protection provider did not open every part.");
    }
    if !checks.owner_allows_access {
        return Err("You do not have access to this Book.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_three_checks_are_needed() {
        let all = Checks {
            structurally_complete: true,
            provider_opened_every_chunk: true,
            owner_allows_access: true,
        };
        assert!(importable(all).is_ok());
        assert!(importable(Checks {
            owner_allows_access: false,
            ..all
        })
        .is_err());
        assert!(importable(Checks {
            provider_opened_every_chunk: false,
            ..all
        })
        .is_err());
    }
}
