# Rollout coverage fixtures

Pinned source: [rust/xtask/tests/deploy_rollout.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/deploy_rollout.rs). Git blob `4e065cbd0755de9f4746ae057ab8b022613cbe3f`.

**Observed at the pin.** Tests compare deployment declarations and rollout coverage, named single restart versus whole scope, and missing script.

**Implementation and preservation contract.** Keep checks static and tied to actual supported script invocation; not an instruction to deploy.

**Acceptance and floor.** One Deployment restarted for multi-Deployment overlay and missing script fail separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
