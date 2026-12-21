# File companion: tracing.yaml

**Exact source:** [infrastructure/kubernetes/base/tracing.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/kubernetes/base/tracing.yaml)

**Git blob:** `5514cdb6c64e281a4f50d5d9fc02e8b499f63ebb` · 3598 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Implementation upgrade

Collector and tracing transport declarations identify destinations, not whether a particular trace was ingested.

## Proposed acceptance (NotRun)

Render Collector and Jaeger bindings from inert manifests and simulate exporter unavailable; retain explicit missing trace coverage with zero network calls.
