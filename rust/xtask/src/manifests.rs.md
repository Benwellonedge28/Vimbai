# Deployment manifest cross-checks

Pinned source: [rust/xtask/src/manifests.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/manifests.rs). Git blob `120507b5e97e18717a4940ae3392f377de803305`.

**Observed at the pin.** all reads configured infrastructure paths; manifest_problems, store_problems, deployed_but_unrouted and unanswerable_probes check distinct configuration inconsistencies.

**Implementation and preservation contract.** Preserve each static comparison and limitations of parsing and configured paths; avoid declaring clusters healthy from a checked manifest.

**Acceptance and floor.** Add unserved probe, missing backend or conflicting store key; report independently while leaving manifests and runtime untouched.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
