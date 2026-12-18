# Contract and relative-price allocation

Pinned source: [rust/crates/calculations/ifrs/src/revenue.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/revenue.rs). Git blob `6a8ea2b7a39b2cc8654391686035a8638e478d8c`.

**Observed at the pin.** recognize_revenue links obligations to supplied contract, allocates Money by relative standalone prices and models missing progress zero and collection probability0.95.

**Implementation and preservation contract.** Keep numeric treatment and relationships; supplied progress is not verified fulfilment or posted revenue.

**Acceptance and floor.** Transaction90 with standalone60 and30 allocates60 and30; zero/absent progress not satisfied; use large exact amounts.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
