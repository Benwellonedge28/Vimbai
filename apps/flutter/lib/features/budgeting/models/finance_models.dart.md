# File companion: finance_models.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| A total the engine leaves out is unknown, not zero, and the lines without a figure are named | `a missing figure is named, and nothing is called fine` in `test/features/budgeting/budget_comparison_test.dart` |
| A percentage is an exact figure, and there is none where nothing was budgeted | `more income is green, more cost is red, and no budget says so` in the same file |

**Exact source:** [apps/flutter/lib/features/budgeting/models/finance_models.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/budgeting/models/finance_models.dart)

**Git blob:** `b648f3a2c4aa1f750bbdea30ecb2b67c8835a105` · 17350 bytes · mode `100644`

**Profile and scope:** Flutter model. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Budget.fromJson accepts typed BudgetItem instances and maps but falls back to the current clock for absent periods and USD for absent currency. Preserve those convenience defaults only in a compatibility view; a qualified budget must require explicitly declared dates and unit and must not silently discard malformed items from an otherwise qualified revision.

## Proposed acceptance (NotRun)

Decode equivalent typed and map line representations for a fixed dated EUR budget with exact amount 9.000001; require equivalent normalized values. Remove currency or add a malformed item and require partial or invalid qualification; repeat under two injected dates and prove absent date does not become an asserted budget period.
