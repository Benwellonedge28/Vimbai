# File companion: bank_account_detail_page.dart

**Exact source:** [apps/flutter/lib/features/banking/presentation/bank_account_detail_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/banking/presentation/bank_account_detail_page.dart)

**Git blob:** `02f4e2604ba126960fc0fc2b9caf86aed793d9c8` · 8339 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The pinned reconciling dialog transmits optional notes without a matchedEntryId and refreshes after a success response. In the upgraded page, a notes-only action may acknowledge annotation but must not display a verified reconciliation without authorized transaction-to-entry matching evidence and a refreshed owner result for the same connection.

## Proposed acceptance (NotRun)

Enter notes on transaction T1 and simulate a successful annotations-only response; require notes shown with unmatched state. Then inject a confirmed match for B2 into a pending refresh of B1/T1 and ensure it cannot appear as the current match or count in totals.
