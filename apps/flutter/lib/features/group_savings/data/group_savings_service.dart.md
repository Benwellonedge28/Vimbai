# File companion: group_savings_service.dart

**Exact source:** [apps/flutter/lib/features/group_savings/data/group_savings_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/group_savings/data/group_savings_service.dart)

**Git blob:** `b61841d3194e1d9b0d8083c43fac81a03ff234bf` · 5766 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

contribute transmits member ID and exact amount, while cycle advance and payout listing are separate routes. The upgraded contribution contract scopes the response to the eligible group/member/cycle and distinguishes an owner contribution receipt from payment, cycle change or external settlement.

## Proposed acceptance (NotRun)

Send synthetic USD5.000001 for Group G, member M, cycle 2. A response lacking matching group/cycle contribution evidence remains unresolved and must not imply disbursement. A qualified contribution receipt can be listed in G cycle 2 without any new payout event.
