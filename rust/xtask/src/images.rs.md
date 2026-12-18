# Image declaration parity

Pinned source: [rust/xtask/src/images.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/images.rs). Git blob `cf581eed3ec4e622ff43adefe170e3c0b938bc06`.

**Observed at the pin.** pulled, published and published_dockerfiles inventory manifest and workflow declarations; unpublished_images compares the repository-owned image namespace.

**Implementation and preservation contract.** Keep external registry distinction and configured Dockerfile mapping. A declared build/publish target is not registry availability or immutable running digest proof.

**Acceptance and floor.** Missing publication, stale unused image and unrelated external registry are exercised separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
