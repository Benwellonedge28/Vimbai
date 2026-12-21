# File companion: prometheus.yml

**Exact source:** [infrastructure/monitoring/grafana/provisioning/datasources/prometheus.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/monitoring/grafana/provisioning/datasources/prometheus.yml)

**Git blob:** `ccd997ee61e3c871a956114e10bf83369353fdaf` · 220 bytes · mode `100644`

**Profile and scope:** Monitoring. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Implementation upgrade

Provisioned Prometheus and Jaeger are independent source bindings with unobserved health until measured.

## Proposed acceptance (NotRun)

Read inert provisioned entries and compare distinct type and target; unavailable metrics must not fall back to traces or count as zero.
