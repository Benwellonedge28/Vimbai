# File companion: tax_ledger.dart

**Exact source:** [apps/flutter/lib/features/tax/data/tax_ledger.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/tax/data/tax_ledger.dart)

**Git blob:** `ff34c4ea228a41c47d56a8fd19316555d5aa776f` · 13070 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Movement display preserves owner record type and exact amount; payment reversal may not be treated as another successful payment.

## Proposed acceptance (NotRun)

Decode equal-amount paid and returned records with distinct IDs; assert moved amount matches but labels and durable origin remain distinct.
