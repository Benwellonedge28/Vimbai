# File companion: alert_rules.yml

**Exact source:** [infrastructure/monitoring/alert_rules.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/monitoring/alert_rules.yml)

**Git blob:** `faf6030dea04748fec982ea489fb8d7ca2310b07` · 5766 bytes · mode `100644`

**Profile and scope:** Monitoring. Scope applies to this pinned file only. [Implementation profiles](../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Implementation upgrade

Missing series coverage is not interchangeable with measured healthy service state.

## Proposed acceptance (NotRun)

Use an isolated rules fixture with observed down then a missing time series, and assert down and unknown coverage stay distinguishable; no real alerts or notifications.
