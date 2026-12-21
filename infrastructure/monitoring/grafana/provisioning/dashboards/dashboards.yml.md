# File companion: dashboards.yml

**Exact source:** [infrastructure/monitoring/grafana/provisioning/dashboards/dashboards.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/monitoring/grafana/provisioning/dashboards/dashboards.yml)

**Git blob:** `24e78399c0f1504b83087fd1c319eb2cdb25a36c` · 144 bytes · mode `100644`

**Profile and scope:** Monitoring. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Implementation upgrade

Provisioned dashboard directory is only a discovery source, never proof dashboard loaded.

## Proposed acceptance (NotRun)

Use temporary mounted fixture with one valid dashboard then an empty mount; retain exact missing dashboard diagnostic without creating a replacement dashboard.
