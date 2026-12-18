# File companion: ci-main.yml

**Exact source:** [.github/workflows/ci-main.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml)

**Git blob:** `2eb54441c96cbe2806419e20522654f15f862eb8` · 5270 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Report required matrix lane execution

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2eb54441c96cbe2806419e20522654f15f862eb8`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** CI owner

**Typed input and preconditions:** Pinned detects changes and runs applicable Go/Flutter lanes, including debug APK..

**Required result:** Record required lane topology, changeset basis, exact candidate and run outcomes. Distinct check and deliverable evidence.

**Failure/no-effect boundary:** No skipped checks promoted to pass.

**Acceptance cases (NotRun):**

- B108-17-A: Empty Go matrix reports unexercised.
- B108-17-B: Flutter tests pass but missing APK does not qualify artifact lane.


## Batch 117 implementation handoff

Keep change-detection outcomes distinct from cutover case outcomes. A skipped or green frontend/Go lane does not certify storage-side effects. [Cutover implementation handoff](../../../review/BATCH-117-IMPLEMENTATION-HANDOFF.md).
