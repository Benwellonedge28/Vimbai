# File companion: position.dart

**Exact source:** [apps/flutter/lib/features/accounting/data/position.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/data/position.dart)

**Git blob:** `d68624e25c859099c1366b2208163f2e6d3d42c7` · 4885 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Require complete position evidence for balanced label

[Review scope](../../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d68624e25c859099c1366b2208163f2e6d3d42c7`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting read adapter

**Typed input and preconditions:** Scoped cut, assets/liabilities/equity, Currency and activity/coverage state; pinned calculates exact gap and treats empty separately.

**Required result:** Return Balanced or Unbalanced for complete comparable nonempty cut, NoActivity for confirmed empty; otherwise Unavailable

**Failure/no-effect boundary:** Zero computed difference on missing rows does not qualify

**Acceptance cases (NotRun):**

- B107-25-A: A100/L30/E70 verified gives Balanced
- B107-25-B: Incomplete position with same arithmetic gives Unavailable


## Reconciled implementation contract: Balance sheet position with coverage status

### Ownership

This file owns Render existing assets/liabilities/equity and exact equality without inventing a completeness claim.

### Does not own

This file does not own Ledger close, posting, owner authorization or reconstruction of missing balances.

### Invariants

The current projection hides zero carrying rows, computes the exact absolute gap and selects balances from equal totals except the empty-zero case. Qualified position needs same-cut source completeness as independent evidence; equal partial totals remain unverified.

### Integration

~~~text
Comparable synthetic BalanceSheet at one time cut
   ↓
Balance sheet position with coverage status
   ↓
Position summary and accessibility text
~~~

### Scalability

Bound projection to materialized relevant sections or report partial coverage; do not equate a truncated section with empty.

### Determinism

Keep current value sort and use stable account IDs for proposed exact tie resolution; same cut yields same gap.

### Resource safety

Reuse exact types; do not deep-copy full source history to render a summary.

### Errors

Distinguish incomplete or mismatched cuts from verified imbalance and verified equality.

### Serialization

Preserve asOfDate, ExactAmount gap, carrying rows and legacy verdict; add a separate versioned qualification state at presenter boundary.

### Testing

**Proposed; NotRun.** Supply assets 100 and liabilities plus equity 100 with one section incomplete; show an unverified gap of zero, then mark balanced only when all relevant sections qualify.
