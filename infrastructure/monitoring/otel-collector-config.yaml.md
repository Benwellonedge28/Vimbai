# File companion: otel-collector-config.yaml

**Exact source:** [infrastructure/monitoring/otel-collector-config.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/monitoring/otel-collector-config.yaml)

**Git blob:** `81be4cfd5bd2a34f2cd38972bf5da8e272194766` · 1169 bytes · mode `100644`

**Profile and scope:** Monitoring. Scope applies to this pinned file only. [Implementation profiles](../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Implementation upgrade

Trace and metric pipelines reference explicit processor and exporter roles; one pipeline's success does not qualify another.

## Proposed acceptance (NotRun)

Offline-parse both pipeline paths, remove synthetic metric exporter from its registry, and require metric readiness fail independently of valid trace references.
