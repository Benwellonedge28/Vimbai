# File companion: api-gateway.yaml

**Exact source:** [infrastructure/kubernetes/base/api-gateway.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/kubernetes/base/api-gateway.yaml)

**Git blob:** `3f4e66f33a75e6836d69917bb05215c6a3e41861` · 2317 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Verify traffic readiness and metrics exposure independently

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `3f4e66f33a75e6836d69917bb05215c6a3e41861`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Gateway and release owners

**Typed input and preconditions:** Pinned GET root probes at 8081 and LoadBalancer HTTP and metrics ports; approved route and exposure inventory..

**Required result:** Qualify protected route dependencies and effective exposure independently; production metrics reachability follows explicit policy.

**Failure/no-effect boundary:** Root health cannot prove identity dependency or approved metrics audience.

**Acceptance cases (NotRun):**

- B108-22-A: Root passes but expected authorization dependency unavailable: protected traffic not ready.
- B108-22-B: Rendered exposure inventory must match approved scope before activation.


## Implementation upgrade

Gateway readiness probe, desired replica count and HPA policy express different evidence.

## Proposed acceptance (NotRun)

Render three replicas with valid probe declarations and mock one ready Pod; report observed one readiness separately rather than three because desired replicas are three.
