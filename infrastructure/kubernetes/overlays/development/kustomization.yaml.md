# File companion: kustomization.yaml

**Exact source:** [infrastructure/kubernetes/overlays/development/kustomization.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/kubernetes/overlays/development/kustomization.yaml)

**Git blob:** `91c9c4fe2645707fe6c7559a5d03954f2026997a` · 949 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Verify local image inventory explicitly

[Review scope](../../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `91c9c4fe2645707fe6c7559a5d03954f2026997a`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Developer tooling owner

**Typed input and preconditions:** Pinned one replica patches and local transforms for selected images, not all gateway artifacts..

**Required result:** Enumerate resolved image sources/digests by workload and allowed pull mode; keep development scope distinct.

**Failure/no-effect boundary:** No assumption that namespace/tag implies offline or production equivalence.

**Acceptance cases (NotRun):**

- B108-27-A: Remote gateway is explicit in render evidence; development is not fully offline.
- B108-27-B: Qualified local image set is development-only and not reusable as production evidence.


## Implementation upgrade

Development namespace and its image substitutions must stay specific to this overlay.

## Proposed acceptance (NotRun)

Offline-render development and production; confirm dev-only namespace/substitutions do not leak into production and no Kubernetes requests occur.
