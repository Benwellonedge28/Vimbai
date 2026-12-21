# File companion: take_payment_in_sheet.dart

**Exact source:** [apps/flutter/lib/features/invoicing/presentation/take_payment_in_sheet.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/presentation/take_payment_in_sheet.dart)

**Git blob:** `8bd95fe52c4aae4effad203ddaeb91599c560356` · 9407 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The sheet records money-in against a chosen cash/bank account and selected receivable account. A cash-book receipt alone does not prove invoice allocation; expose both separately and retain the receipt on allocation lookup failure.

## Proposed acceptance (NotRun)

Record USD12 money-in for invoice I3 to cash account A. Return verified cash entry C7 but no invoice allocation and show cash recorded, allocation unresolved; closing and reopening must not call cash.record again to manufacture a payment.
