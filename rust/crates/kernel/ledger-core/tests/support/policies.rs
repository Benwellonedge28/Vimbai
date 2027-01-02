//! Policy editions for the integration tests. Edition A and a changed edition B are different records with different expected results;
//! nothing here evaluates a real policy.

pub struct FixturePolicy {
    pub edition: u32,
    pub expects_decision: bool,
}

pub const EDITION_A: FixturePolicy = FixturePolicy {
    edition: 1,
    expects_decision: false,
};
pub const EDITION_B: FixturePolicy = FixturePolicy {
    edition: 2,
    expects_decision: true,
};
