# File companion: worker.yaml

**Exact source:** [infrastructure/kubernetes/base/worker.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/kubernetes/base/worker.yaml)

**Git blob:** `5f61b444eebb424d33273aa3a742c2b9ca328c99` · 1046 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Fence replacement around original job claim

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `5f61b444eebb424d33273aa3a742c2b9ca328c99`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Runtime and job owners

**Typed input and preconditions:** Pinned one replica/Recreate and periodic worker backed by configured store; job cut and lease identity required..

**Required result:** Independent receipt attests one execution per scheduled occurrence across replacement; verify resumed attempt outcomes at same identity.

**Failure/no-effect boundary:** Replica count, scheduling interval and no HTTP Service do not prove completion.

**Acceptance cases (NotRun):**

- B108-25-A: Old worker loses acknowledgment after job result: replacement resolves original owner receipt.
- B108-25-B: No independent completion evidence means not ready for job acceptance.


## Implementation upgrade

Desired single worker and completed business jobs are independent observations.

## Proposed acceptance (NotRun)

Render one Worker replica and supply local fixture with zero job receipts and failed readiness. Report desired one but no confirmation of runnable worker or completed job.
