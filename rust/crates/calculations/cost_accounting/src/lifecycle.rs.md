# Lifecycle cost models

Pinned source: [rust/crates/calculations/cost_accounting/src/lifecycle.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/lifecycle.rs). Git blob `5964de9d0cbf8dfd5ccf96d421128e54e74455de`.

**Observed at the pin.** create_model accumulates phase costs and duration; nonpositive duration guarded; compare_models selects valid indices and finds lowest supplied cost.

**Implementation and preservation contract.** Maintain filtering and domain guard; discount input alone not verified discounted valuation or approval.

**Acceptance and floor.** Empty phases, zero duration, two models and out-of-range compared indices.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
