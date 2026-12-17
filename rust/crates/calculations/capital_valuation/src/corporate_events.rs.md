# Corporate event models

Pinned source: [rust/crates/calculations/capital_valuation/src/corporate_events.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/corporate_events.rs). Git blob `8c7ccf52637140b199fbe76b2c7dfa2b6826c558`.

**Observed at the pin.** Uses fixed deal mixes and post-merger bands; synergy discounts months/12 and adds10 percent integration cost; modeled IRR is CAGR; divestiture adds retained value to gain.

**Implementation and preservation contract.** Preserve heuristics and text; no actual terms, sale, journal or approval.

**Acceptance and floor.** Hybrid100 yields60/20/20; zero integration denominator branch and varying retained value.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).
