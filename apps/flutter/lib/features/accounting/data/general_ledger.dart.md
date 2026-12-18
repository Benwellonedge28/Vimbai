# File companion: general_ledger.dart

**Exact source:** [apps/flutter/lib/features/accounting/data/general_ledger.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/data/general_ledger.dart)

**Git blob:** `8a4e33bbd7568bfff7909c7f3422f7a0d92c26a1` · 5695 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Bind paginated rows to one original ledger cut

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8a4e33bbd7568bfff7909c7f3422f7a0d92c26a1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting read adapter

**Typed input and preconditions:** Scope, snapshot Cut, exact lines, stable IDs and pagination cursor; pinned defaults omitted lists/counters.

**Required result:** Show explicit coverage and stable exact pagination only if every page bound to same cut

**Failure/no-effect boundary:** Missing/incomplete rows cannot qualify empty; no joined totals across cuts

**Acceptance cases (NotRun):**

- B107-24-A: Large exact amount remains exact through same-cut pagination
- B107-24-B: Missing page prevents certified empty or totals
