# File companion: finance_api_service.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| The budget comparison reads the general ledger once, for the budget's own dates. Until 2026-12-27 it compared every line with nothing spent | `a large budget reaches the variance engine and comes back exact` in `test/features/budgeting/create_budget_test.dart` |

What the engine is asked for the financial ratios, and how the answer is read, is in [financial_ratios_exchange.dart](financial_ratios_exchange.dart.md) since 2026-12-26.

**Exact source:** [apps/flutter/lib/features/budgeting/data/finance_api_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/budgeting/data/finance_api_service.dart)

**Git blob:** `219b4a3c6e23d35ac4fd28e8cba36788a542cfbd` · 12904 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

getBudgetVarianceAnalysis currently substitutes exact zero for a missing value in its per-item actuals map. Retain the legacy wire shape where required but in the qualified variance path only explicit zero under the matching budget item, Book and period is observed zero; missing actuals must be surfaced as incomplete rather than sent as actual zero.

## Proposed acceptance (NotRun)

For two booked lines at USD40 and USD60, provide exact actual 0 for the first and omit the second. Assert the qualified result labels the first as observed zero and the second missing, with no complete variance total. Provide a B2 observation using a matching item ID and verify it is still missing for the B1 query.
