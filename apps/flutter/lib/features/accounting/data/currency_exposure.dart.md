# File companion: currency_exposure.dart

**Exact source:** [apps/flutter/lib/features/accounting/data/currency_exposure.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/data/currency_exposure.dart)

**Git blob:** `3e8ea1ee3b376a86f9341d4a0d0361f7bdfb63f3` · 8078 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Keep native and carrying basis distinct

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `3e8ea1ee3b376a86f9341d4a0d0361f7bdfb63f3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting read adapter

**Typed input and preconditions:** Native Currency, carrying basis, scoped ExposureCut and unmatched receipts; pinned exact values can have zero fallback.

**Required result:** Present explicit qualified native/carrying/outstanding values and separate unmatched evidence

**Failure/no-effect boundary:** Absence is not fully settled and cannot be coerced to zero in protected view

**Acceptance cases (NotRun):**

- B107-21-A: Known exact outstanding zero with matching cut stays zero
- B107-21-B: Missing outstanding values do not close exposure
