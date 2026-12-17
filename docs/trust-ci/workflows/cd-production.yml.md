# File companion: cd-production.yml

**Exact source:** [.github/workflows/cd-production.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml)

**Git blob:** `2cc32c419b14c332994d193ca188509a45883159` · 3241 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Require observed production image receipt

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2cc32c419b14c332994d193ca188509a45883159`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Release Operations

**Typed input and preconditions:** Pinned builds/pushes core images; deployment and health steps gated by configured kubeconfig..

**Required result:** Verify environment approval and exact per-workload runtime image digests plus image-tested provenance and rollback plan.

**Failure/no-effect boundary:** Skipped health or build success cannot assert deployment.

**Acceptance cases (NotRun):**

- B108-14-A: Missing kubeconfig is NotRun.
- B108-14-B: Healthy pods with mismatched digests block certification.


## Batch 117 implementation handoff

Protected rollout requires matching staged candidate digest, governance and target-specific evidence before activation. Retain existing workflow behavior as compatibility only until a separately reviewed design is implemented. [Cutover implementation handoff](../../../review/BATCH-117-IMPLEMENTATION-HANDOFF.md).
