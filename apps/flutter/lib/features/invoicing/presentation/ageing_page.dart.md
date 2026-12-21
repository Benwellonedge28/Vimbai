# File companion: ageing_page.dart

**Exact source:** [apps/flutter/lib/features/invoicing/presentation/ageing_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/presentation/ageing_page.dart)

**Git blob:** `7333c64ca6ee8ec26e41c5e50bae6ecdc1f7f525` · 5648 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Receivables ageing empty versus incomplete snapshot

### Ownership

This file owns Present existing ageing bands and exact labelled dates without claiming an incomplete view proves nothing is owed.

### Does not own

This file does not own Do not mutate invoices, contact customers or perform settlement actions.

### Invariants

Current body treats null or report.isEmpty as Nothing is owed, so nothing is late. Keep the qualified zero claim for complete same-cut evidence only; an unavailable account band remains unknown and does not reset the tally.

### Integration

~~~text
Synthetic ageing snapshot, date basis and explicit band coverage
   ↓
Receivables ageing empty versus incomplete snapshot
   ↓
Local ageing screen and screen-reader text
~~~

### Scalability

Page or display bounded groups while retaining visible coverage status.

### Determinism

Use the stated cut and due-date basis consistently; continue exact Money formatting in each reported currency.

### Resource safety

Use local fixture data only and avoid any new source calls.

### Errors

Differentiate read failure, absent report, incomplete groups and qualified zero.

### Serialization

Preserve legacy ageing rows, date labels, amounts and invoice counts; keep completeness independent.

### Testing

**Proposed; NotRun.** Pass null, a missing last band, and a qualified empty report for the same date. Only the qualified case may say nothing owed or late.
