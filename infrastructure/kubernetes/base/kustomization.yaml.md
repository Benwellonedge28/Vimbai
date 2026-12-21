# File companion: kustomization.yaml

**Exact source:** [infrastructure/kubernetes/base/kustomization.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/kubernetes/base/kustomization.yaml)

**Git blob:** `1d43ceac2088eb9b2398dd3dc5ee62f1a1d43316` · 1524 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Implementation upgrade

Base resource registration must distinguish missing include and rendered success from live deployment.

## Proposed acceptance (NotRun)

Render offline fixture after omitting one referenced local manifest; expect structured missing-reference failure and no change to active state.
