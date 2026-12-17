# Modeled credit risk

Pinned source: [rust/crates/calculations/market_risk/src/credit.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/credit.rs). Git blob `39f40233b98489d1b0e9813a9e17be9c75ff5827`.

**Observed at the pin.** analyze weights financial/qualitative 70/30 and estimates PD×LGD×EAD; historical_pd guards empty evidence.

**Implementation and preservation contract.** Preserve legacy grade and facility assumptions without lending approval or verified credit evidence.

**Acceptance and floor.** Grade90 versus below and historical count20/1000=.02 versus empty.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
