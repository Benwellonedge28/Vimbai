# File companion: deploy.sh

**Exact source:** [scripts/deploy.sh](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/scripts/deploy.sh)

**Git blob:** `daa1783e072b4723ceb03d802366fb26ed70be1e` · 2227 bytes · mode `100755`

**Profile and scope:** Operator script. Scope applies to this pinned file only. [Implementation profiles](../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Batch 108 readiness rider: Constrain rollout to approved overlay inventory

[Review scope](../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `daa1783e072b4723ceb03d802366fb26ed70be1e`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Release Operations

**Typed input and preconditions:** Pinned script applies overlay then enumerates all Deployments in namespace, restarts and waits..

**Required result:** Qualified plan binds cluster/namespace, overlay and exact intended workload IDs/digests; reject unmatched items. Observe actual digest after rollout, not desired tags.

**Failure/no-effect boundary:** No production activation from plan, apply, restart or ready text alone; never alter unrelated deployment.

**Acceptance cases (NotRun):**

- B108-09-A: Extra preexisting unrelated deployment is untouched under qualified plan.
- B108-09-B: Rollout Ready at different actual image digest keeps release unqualified.
