# Absorption costing and pricing

Pinned source: [rust/crates/calculations/cost_accounting/src/absorption.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/absorption.rs). Git blob `8424b0713c6b51c1472e46b05a67f219abaf4457`.

**Observed at the pin.** product_cost sums direct materials labor and expenses then manufacturing overhead; overhead_absorption divides by positive base; cost_plus_pricing applies percent markup.

**Implementation and preservation contract.** Retain float shapes and zero-output/base behavior; calculator result is not a stock or journal receipt.

**Acceptance and floor.** Overhead15000 on base5000 gives3; base zero guard; cost250 at20 percent price300.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
