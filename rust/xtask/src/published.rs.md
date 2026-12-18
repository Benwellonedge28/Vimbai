# Published route inventory and snapshot

Pinned source: [rust/xtask/src/published.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/published.rs). Git blob `0a6187dbe6775e853f6619618fdafdae059cbf0e`.

**Observed at the pin.** addresses, per_service, answers and overlaps compare method/path address identity; snapshot and write support deterministic generation/checking.

**Implementation and preservation contract.** Preserve generated snapshot semantics and duplicate detection. Check mode must not mutate; matching declared route is not live authorization or readiness.

**Acceptance and floor.** Nonmatching method, overlapping forwarding prefix and stale snapshot should be independent negative fixtures.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
