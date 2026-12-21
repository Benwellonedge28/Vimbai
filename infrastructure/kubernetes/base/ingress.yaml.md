# File companion: ingress.yaml

**Exact source:** [infrastructure/kubernetes/base/ingress.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/kubernetes/base/ingress.yaml)

**Git blob:** `5c874c6ab93033144df1c4d4c6559d81b5a934c7` · 735 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Implementation upgrade

Rendered ingress dispatch target is configuration only and does not demonstrate backend health or owner effects.

## Proposed acceptance (NotRun)

Parse a synthetic rule and match exact Service name/port; when referenced Service absent fail static binding without calling ingress.
