# Workspace member coverage fixtures

Pinned source: [rust/xtask/tests/workspace_membership.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/workspace_membership.rs). Git blob `392b5182d665e6f3ef5b173038ed20d1aa18ac82`.

**Observed at the pin.** Tests repository crates are members, missing crate/member definitions, and intentionally separate workspace declaration.

**Implementation and preservation contract.** Keep declared separation explicit and scope coverage/lint evidence only to targets actually built.

**Acceptance and floor.** An unlisted crate and declared member with no crate both fail; declared clean separation handled independently.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
