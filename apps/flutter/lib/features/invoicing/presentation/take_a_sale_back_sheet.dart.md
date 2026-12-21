# File companion: take_a_sale_back_sheet.dart

**Exact source:** [apps/flutter/lib/features/invoicing/presentation/take_a_sale_back_sheet.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/invoicing/presentation/take_a_sale_back_sheet.dart)

**Git blob:** `2a3d29632661f81cfe95f849587b41687eed41a0` · 10184 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Tax preview depends on invoice/date/gross and exact chosen tax names. A previous preview may not authorize posting after tax choices change, and the sheet must keep the original invoice immutable.

## Proposed acceptance (NotRun)

Ask for tax preview X, then change to Y. Make Y return before X and assert only Y's tax basis is shown and sent; stale X cannot update preview or get posted. The final credit receipt references the original invoice without modifying its issued values.
