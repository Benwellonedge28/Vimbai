# File companion: registry-cleanup.yml

**Exact source:** [.github/workflows/registry-cleanup.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/registry-cleanup.yml)

**Git blob:** `abcee637dc776409d2a44bb6023d9f0d0db92cfa` · 4027 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Preserve active and recovery artifacts

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `abcee637dc776409d2a44bb6023d9f0d0db92cfa`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Registry Operations

**Typed input and preconditions:** Pinned scheduled/manual retention enumerates bounded versions; warnings on delete failure..

**Required result:** Require full authenticated inventory and approved protection map, no deletion of active or pinned fallback digests; treat planning as no-op.

**Failure/no-effect boundary:** Partial inventory or unproved artifact usage blocks protected cleanup.

**Acceptance cases (NotRun):**

- B108-19-A: Incomplete result list prevents proposed eligibility.
- B108-19-B: Older digest used for tested rollback stays retained.
