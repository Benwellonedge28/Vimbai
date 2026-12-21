# File companion: buy_stock_page.dart

**Exact source:** [apps/flutter/lib/features/payables/presentation/buy_stock_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/payables/presentation/buy_stock_page.dart)

**Git blob:** `0340480e4a03facebec396d698749d2a401a2b3b` · 14014 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The form posts accounts-payable purchase data for one supplier, order, currency and date. Preserve a scoped draft and operation ID after an ambiguous reply; the page must not treat a returned financial receipt as proof of stock arrival or payment.

## Proposed acceptance (NotRun)

Save stock order O3 for supplier V4 while the fake engine commits then drops the reply. Assert entered exact totals and due date are recoverable and lookup uses O3 without a new posting. A subsequent receipt confirms payable recording only, not stock receipt or money-out.
