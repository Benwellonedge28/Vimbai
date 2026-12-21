# File companion: sync-server.yaml

**Exact source:** [infrastructure/kubernetes/base/sync-server.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/kubernetes/base/sync-server.yaml)

**Git blob:** `a9dcee421c4adae15362d83b8c1aac5f13943557` · 1654 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Keep sync delivery distinct from posting

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `a9dcee421c4adae15362d83b8c1aac5f13943557`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Sync owner

**Typed input and preconditions:** Pinned Deployment and Service use health on configured workload; qualified device evidence and authority matrix..

**Required result:** Verify scoped sync and original operation replay separately from journal authority.

**Failure/no-effect boundary:** Healthy transport cannot imply posting or bypass Book authorization.

**Acceptance cases (NotRun):**

- B108-24-A: Wrong Book evidence refused despite health passing.
- B108-24-B: Authorized retry reads one original outcome; no new journal is inferred.


## Implementation upgrade

Sync startup readiness and qualified owner application cannot be inferred from transport availability.

## Proposed acceptance (NotRun)

Synthetic probe healthy while independent replicated-time checkpoint is unavailable; show ready transport and unknown apply state without any deployment.
