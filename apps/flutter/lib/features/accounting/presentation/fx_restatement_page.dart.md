# File companion: fx_restatement_page.dart

**Exact source:** [apps/flutter/lib/features/accounting/presentation/fx_restatement_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/presentation/fx_restatement_page.dart)

**Git blob:** `bb678427949e83c711c98dc314b43a9c7809760f` · 11362 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The pinned page calls restate separately for each selected currency after accepting user-supplied closing rates. The upgraded page must freeze the selected Book, date, currency and rate at submission and expose each result independently rather than imply an atomic multi-currency success. A late result from an old Book may not update the active Book's page.

## Proposed acceptance (NotRun)

Submit EUR and GBP valuation requests with exact typed rates; simulate verified EUR result and GBP closed-period refusal. Assert two separate outcome entries, no all-succeeded message and no replay of EUR when handling the GBP error. Repeat with a pending B1 response, switch to B2, and assert it cannot append to B2's outcome list.
