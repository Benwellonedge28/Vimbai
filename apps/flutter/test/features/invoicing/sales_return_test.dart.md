# File companion: sales_return_test.dart

**Exact source:** [apps/flutter/test/features/invoicing/sales_return_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/invoicing/sales_return_test.dart)

**Git blob:** `02e58af7f35675206100c0583e13f78f2924188b` · 4083 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

A journal-entry-looking response ID is separate from a qualified refund or durable effect; preserve engine refusal wording without converting a pending return to settled.

## Proposed acceptance (NotRun)

Fake response carries the test's journal ID je-9 and accepted return amount but no durable effect or refund receipt. Render pending effect and not refunded; a refusal still displays the source reason and shows no new entry.
