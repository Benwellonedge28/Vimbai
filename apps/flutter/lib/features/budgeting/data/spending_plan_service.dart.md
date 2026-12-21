# File companion: spending_plan_service.dart

**Exact source:** [apps/flutter/lib/features/budgeting/data/spending_plan_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/budgeting/data/spending_plan_service.dart)

**Git blob:** `bf662a42d3bfc23f808a6df64e41fd851cf955d4` · 7221 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

keep validates nonempty dates and compares their string representations; qualify YYYY-MM-DD as real calendar dates before comparing them, pin normalized account identity for duplicate detection, and retain the exact positive amounts and Book scope in the serialized request. Invalid dates or duplicate normalized accounts must not invoke a create call.

## Proposed acceptance (NotRun)

Submit valid dates 2026-05-01 through 2026-05-31 and USD1.000001 on one qualified account; assert one request carries that exact amount. Submit impossible 2026-02-30 and, separately, two lines with the same account after identifier normalization; assert both fail locally and the create count stays at one.
