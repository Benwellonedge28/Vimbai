# File companion: accrual_posting.dart

**Exact source:** [apps/flutter/lib/features/accruals/data/accrual_posting.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accruals/data/accrual_posting.dart)

**Git blob:** `b9922d5311e199be62aeedfd321a665e53c0f151` · 18132 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Read release receipt not status flag

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b9922d5311e199be62aeedfd321a665e53c0f151`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting plus Ledger Services

**Typed input and preconditions:** BookScope, period, amount, receipt ID; pinned maps verified statuses only with required shape and also exposes journal flag.

**Required result:** Use VerifiedRelease or LegacyHint or NeedsReview; qualified actual must bind owner receipt to scope and amount

**Failure/no-effect boundary:** Flag or equal amount cannot prove release

**Acceptance cases (NotRun):**

- B107-19-A: Flag true without owner receipt remains projection
- B107-19-B: Receipt from different Book cannot qualify even if same exact amount


## Implementation upgrade

A release with recognized evidence status still requires its journal, date and amount; missing fields remain review instead of inferring a posting.

## Proposed acceptance (NotRun)

Decode an otherwise confirmed release missing its journal and verify needsReview; then supply complete exact references and verify qualified projection without a store call.
