# Static module reachability

Pinned source: [rust/xtask/src/reachability.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/reachability.rs). Git blob `5d113488ae9a3a8ecd8763dc43dfa96170bd0688`.

**Observed at the pin.** reachable scans references from supported app/adapter entry doors and unreachable_modules lists unresolved module paths.

**Implementation and preservation contract.** Preserve definition of doors and parser scope; imported module count does not prove routes executed, feature build or handler success.

**Acceptance and floor.** A valid source never referenced from an entry door remains unattached; a qualified static edge changes only reachability status.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
