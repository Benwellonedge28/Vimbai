# Rollout coverage check

Pinned source: [rust/xtask/src/deploy.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/deploy.rs). Git blob `a4f96110bc13829c6e2fb1be56e9ce6017a606df`.

**Observed at the pin.** rollout_problems reads deployment script and workflow-text rollout patterns to detect applies without complete rollout coverage.

**Implementation and preservation contract.** Preserve whole-estate versus named subset comparison. Do not use this read-only scan as a deployment, artifact identity or schema compatibility signal.

**Acceptance and floor.** Overlay apply followed by gateway-only restart reports incomplete; whole-namespace evidence requires separate actual executed witness.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
