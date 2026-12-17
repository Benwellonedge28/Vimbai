# Preflight versus pipeline fixtures

Source: [rust/xtask/tests/preflight_coverage.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/preflight_coverage.rs). Pinned Git blob `a6057be663321d255276637958c339d101a522e5`.

**Observed source behavior:** Tests a matching real repository read, detection of checks missing from preflight and rejection of empty preflight.

**Continuation and compatibility contract:** Preserve fixture expectations and static test independence. Test actual pipeline execution and required statuses separately for exact candidate.

**Acceptance and proof limit:** An empty preflight or CI-only analyzer must fail the corresponding contract. Matching command names does not mean either command actually ran.

Design-only; runtime evidence NotRun.
