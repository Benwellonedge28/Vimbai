//! Staging a package before it is used. While staged, it is provisional: its id and source edition are known, but it is
//! not a verified artifact and no content from it is in force.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StagingState {
    Provisional,
    Verified,
    Authorised,
}

pub fn next(state: StagingState, verified: bool, authorised: bool) -> StagingState {
    match (state, verified, authorised) {
        (StagingState::Provisional, true, _) => StagingState::Verified,
        (StagingState::Verified, _, true) => StagingState::Authorised,
        (current, _, _) => current,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staging_moves_one_step_at_a_time() {
        assert_eq!(
            next(StagingState::Provisional, false, true),
            StagingState::Provisional
        );
        assert_eq!(
            next(StagingState::Provisional, true, true),
            StagingState::Verified
        );
        assert_eq!(
            next(StagingState::Verified, true, true),
            StagingState::Authorised
        );
    }
}
