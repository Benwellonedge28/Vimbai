# File companion: cd-staging.yml

**Exact source:** [.github/workflows/cd-staging.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-staging.yml)

**Git blob:** `c5f14247fcbb00f757ea5c4a7938ac4bcfb0648b` · 3026 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Propagate staging evidence by candidate digest

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c5f14247fcbb00f757ea5c4a7938ac4bcfb0648b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Release Operations

**Typed input and preconditions:** Pinned has separate build/push and configured-cluster deployment stages..

**Required result:** Bind actual staging cluster, artifact digest and smoke results; changes invalidate candidate-specific evidence.

**Failure/no-effect boundary:** Staging never supplies independent production approval.

**Acceptance cases (NotRun):**

- B108-15-A: Build success without cluster config leaves deployment NotRun.
- B108-15-B: Changed staging image invalidates prior evidence even if tag is unchanged.


## Batch 117 implementation handoff

If environment setup is absent, label deployment Blocked; no positive target runtime observation. Check the running digest, not mutable image tags. [Cutover implementation handoff](../../../review/BATCH-117-IMPLEMENTATION-HANDOFF.md).
