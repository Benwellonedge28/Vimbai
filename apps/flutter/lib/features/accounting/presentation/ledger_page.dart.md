# File companion: ledger_page.dart

**Exact source:** [apps/flutter/lib/features/accounting/presentation/ledger_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/presentation/ledger_page.dart)

**Git blob:** `454172fe063898e160dfd4239f2440e29f3509c5` · 8673 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The pinned _fetchLedgerBalance sends the selected account number and uses mounted as its async guard. The upgraded view must also bind each response to the selected account, Book and monotonically current request generation. An obsolete completion, failure or finally block cannot replace the accepted view or clear a newer load indicator.

## Proposed acceptance (NotRun)

Start a test ledger read for B1 account 1000, then request B1 account 2000. Complete 1000 first; assert the 2000 spinner stays active and no 1000 amount is rendered under 2000. Complete 2000 and then a stale same-account response from B2; assert only the B1/2000 receipt and exact balance remain visible.
