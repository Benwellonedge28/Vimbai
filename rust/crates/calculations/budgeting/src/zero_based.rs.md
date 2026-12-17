# Prioritized zero-based budget model

Pinned source: [rust/crates/calculations/budgeting/src/zero_based.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/zero_based.rs). Git blob `d1868a348a61ce4667c8369cf9d2aba20bd97326`.

**Observed at the pin.** prepare_zero_based_budget ranks mandatory100 and discretionary50, distributes remaining budget and reports item coverage; JSON defaults absent amount zero, mandatory false.

**Implementation and preservation contract.** Keep ranking and empty guard; modeled funded_amount not appropriation or transfer.

**Acceptance and floor.** Pinned B before A, A600, C unfunded, requested2300 and coverage two-thirds; empty requested/coverage zero.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).
