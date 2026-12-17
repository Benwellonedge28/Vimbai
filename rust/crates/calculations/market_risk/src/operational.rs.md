# Operational loss proxy

Pinned source: [rust/crates/calculations/market_risk/src/operational.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/operational.rs). Git blob `3faae8a8a2d4e265ec9d12f4e1a04644b1d3940c`.

**Observed at the pin.** assess models VaR max loss times2.5 and capital times12.5; indicator flags use inclusive green/amber and do not use red threshold input.

**Implementation and preservation contract.** Preserve fixed model assumptions without presenting them as fitted estimates or approved capital.

**Acceptance and floor.** Loss100 gives250/3125; changing only red threshold unchanged; inclusive boundaries independently.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
