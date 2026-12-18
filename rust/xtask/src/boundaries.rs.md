# Crate dependency boundaries

Pinned source: [rust/xtask/src/boundaries.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/boundaries.rs). Git blob `9c96357bd8294aba42cd2bfe059c5a0305e7880c`.

**Observed at the pin.** graph and violations_of apply family rules; stale_exceptions, unclassified, depending_on_an_app and ledger_authority_outside_the_kernel reveal independent holes.

**Implementation and preservation contract.** Preserve exceptions and fail closed on empty input; lexical manifest scan is not a complete compiled dependency graph.

**Acceptance and floor.** Renamed forbidden dependency, unclassified crate and stale exception remain visible; a legitimate edge stays accepted.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
