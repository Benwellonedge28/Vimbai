# File companion: opening_balances_posting.dart

**Exact source:** [apps/flutter/lib/features/opening_balances/data/opening_balances_posting.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/opening_balances/data/opening_balances_posting.dart)

**Git blob:** `a8561b7e9ce481d3bebdb852c8f7bce1ec42db58` · 6565 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

An opening-set entry date is independent of amount presentation and durable posting proof where needed.

## Proposed acceptance (NotRun)

Decode equal amount fixtures with blank versus explicit date and inspect stated state without altered debit or credit components; no automatic ledger request.
