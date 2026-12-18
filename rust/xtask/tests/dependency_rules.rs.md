# Dependency family and Ledger authority tests

Pinned source: [rust/xtask/tests/dependency_rules.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/dependency_rules.rs). Git blob `5e3aba7bb887273c8b853cd78eded5f46a0f52fd`.

**Observed at the pin.** Tests cover graph completeness, renamed dependencies, family classification, no library-to-binary edges, stale tolerances and kernel authority documentation.

**Implementation and preservation contract.** Do not replace source-graph checks with Cargo success or a smaller default build; preserve documented exceptions.

**Acceptance and floor.** Calculation importing domain and alias of forbidden dependency both fail; owner drift fixture remains.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
