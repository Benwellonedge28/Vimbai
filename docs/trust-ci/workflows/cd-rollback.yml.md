# File companion: cd-rollback.yml

**Exact source:** [.github/workflows/cd-rollback.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-rollback.yml)

**Git blob:** `74a3edd261f762ca6cef1e497818355f885df08f` · 2440 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Preserve explicit rollback scope

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `74a3edd261f762ca6cef1e497818355f885df08f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Release Operations

**Typed input and preconditions:** Pinned manual version/service; blank selects gateway rather than all; rollout status checked..

**Required result:** Show exact selected scope and independently verified previous compatible image/backends; record data history separately.

**Failure/no-effect boundary:** No rewind, implicit all-services, or receipt from unchanged labels.

**Acceptance cases (NotRun):**

- B108-16-A: Blank compatibility request targets gateway only.
- B108-16-B: Healthy pod with wrong expected prior digest fails qualified rollback.


## Batch 117 implementation handoff

A prior image tag alone is not a safe rollback approval; verify one-writer state and post-activation effect history before a version change. [Cutover implementation handoff](../../../review/BATCH-117-IMPLEMENTATION-HANDOFF.md).
