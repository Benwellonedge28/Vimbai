# File companion: kustomization.yaml

**Exact source:** [infrastructure/kubernetes/overlays/production/kustomization.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/kubernetes/overlays/production/kustomization.yaml)

**Git blob:** `21abaa9cf304970a9b3183e99025719b444b957c` · 763 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Verify effective production configuration and rollout

[Review scope](../../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `21abaa9cf304970a9b3183e99025719b444b957c`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Production release owner

**Typed input and preconditions:** Pinned selected replicas patches and WARN config; approved rendered digest and observed workload state..

**Required result:** Compare live digests, actual effective config and qualified replica intent; keep topology and evidence resolution versioned.

**Failure/no-effect boundary:** Desired replicas or ConfigMap revision cannot prove ready workload or consumer acceptance.

**Acceptance cases (NotRun):**

- B108-29-A: Unresolved mutable image reference blocks immutable release.
- B108-29-B: Desired replicas healthy but effective configuration unverified leaves that gate NotRun.


## Implementation upgrade

Production declared namespace and scaling edits are specific to this render and not rollout evidence.

## Proposed acceptance (NotRun)

Render exact patched Deployments for production and compare namespace/name plus counts; an unresolved or duplicate patch target prevents qualification with no active deployment change.
