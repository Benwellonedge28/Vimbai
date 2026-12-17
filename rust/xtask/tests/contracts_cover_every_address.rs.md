# Bidirectional API contract tests

Pinned source: [rust/xtask/tests/contracts_cover_every_address.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/contracts_cover_every_address.rs). Git blob `9525b9ba28534914db6d916e943c1f641d05e2e7`.

**Observed at the pin.** Tests require every published address covered exactly once, no orphan contracts, stable specs and retained handwritten detail/journal caveats.

**Implementation and preservation contract.** Keep both coverage directions and protect original detail; inferred schema from a generated path is not tested.

**Acceptance and floor.** Inject one missing, one orphan and one duplicate declaration; handcrafted warnings must survive regeneration.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
