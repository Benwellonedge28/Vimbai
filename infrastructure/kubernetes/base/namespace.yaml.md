# File companion: namespace.yaml

**Exact source:** [infrastructure/kubernetes/base/namespace.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/kubernetes/base/namespace.yaml)

**Git blob:** `470d2e47d2d9d0d4112c2a39d58d7e0e1daf0d99` · 895 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Implementation upgrade

Namespace declaration does not prove readiness or qualify Secret references.

## Proposed acceptance (NotRun)

Validate name from inert manifest without loading any Secret material; missing Namespace invalidates configured target independently of workload state.
