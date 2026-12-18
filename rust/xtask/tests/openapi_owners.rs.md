# OpenAPI ownership attribution tests

Pinned source: [rust/xtask/tests/openapi_owners.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/openapi_owners.rs). Git blob `c84ec2dc89ec673af8f4c80157b7372e7c1f3b3e`.

**Observed at the pin.** Checks actual owner/crate/domain, handler-local attribution, mixed prefix disagreement, deterministic majority/tie and calculator mapping.

**Implementation and preservation contract.** Preserve disagreement even when presentation assigns majority owner; no authorization inferred from grouping.

**Acceptance and floor.** Mixed-owner group is surfaced, not resolved by alphabetical tie alone; known calculator door maps correctly.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
