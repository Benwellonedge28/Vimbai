# File companion: return_from_customer_test.dart

**Exact source:** [apps/flutter/test/features/invoicing/return_from_customer_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/invoicing/return_from_customer_test.dart)

**Git blob:** `61d08eda313b003dca49409caba42aa5bf46bd58` · 9248 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Retain the original invoice revision and gross-credit composition together, without using a later customer invoice or adding embedded tax twice.

## Proposed acceptance (NotRun)

For the original INV-7 fixture use gross credit 1150 and included tax 150; a same-amount invoice with different ID must not replace original_invoice and total remains 1150.
