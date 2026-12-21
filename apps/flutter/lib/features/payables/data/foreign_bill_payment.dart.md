# File companion: foreign_bill_payment.dart

**Exact source:** [apps/flutter/lib/features/payables/data/foreign_bill_payment.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/payables/data/foreign_bill_payment.dart)

**Git blob:** `21dd0dde95f8ff9aee8bd8bd6e280417f1837f32` · 6734 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The legacy find returns null for no bill and non-200 alike. Scope-qualified callers require distinction among absent, ambiguous, other currency and lookup unavailable states; only a uniquely matched foreign bill with eligible balance can define the FX basis.

## Proposed acceptance (NotRun)

Return two eligible B8 rows for the same vendor with conflicting foreign currency and assert no qualified pick. Compare a completed lookup with no B8 to an unavailable lookup; only the first verifies absence, and neither invokes recordDifference.
