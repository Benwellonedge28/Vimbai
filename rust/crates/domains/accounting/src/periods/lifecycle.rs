//! The period lifecycle: open, closing, closed and reopened are governed, versioned states, not how far a job has got.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Open,
    Closing,
    Closed,
    Reopened,
}

pub fn transition(from: State, to: State, version: u32, expected: u32) -> Result<u32, String> {
    if version != expected {
        return Err(format!(
            "The period is at version {version}, not {expected}."
        ));
    }
    let allowed = matches!(
        (from, to),
        (State::Open, State::Closing)
            | (State::Closing, State::Closed)
            | (State::Closing, State::Open)
            | (State::Closed, State::Reopened)
            | (State::Reopened, State::Closing)
    );
    if !allowed {
        return Err(format!("A period cannot move from {from:?} to {to:?}."));
    }
    Ok(version + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_move_only_along_governed_paths() {
        assert_eq!(transition(State::Open, State::Closing, 1, 1).unwrap(), 2);
        assert!(transition(State::Open, State::Closed, 1, 1).is_err());
        assert!(transition(State::Closing, State::Closed, 2, 1).is_err());
    }
}
