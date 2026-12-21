# File companion: stock_adjustments_posting.dart

**Exact source:** [apps/flutter/lib/features/stock_adjustments/data/stock_adjustments_posting.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/stock_adjustments/data/stock_adjustments_posting.dart)

**Git blob:** `3e2384711b471115fceabef7799c6c4b32175ca2` · 5436 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep original stock adjustment identity and exact direction; a calculated count difference is not evidence of durable posting.

## Proposed acceptance (NotRun)

Decode two same-sized opposite adjustments from fake read results and retain separate direction and IDs; read itself cannot update stock or issue a journal.
