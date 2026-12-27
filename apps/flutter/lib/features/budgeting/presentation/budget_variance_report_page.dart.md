# File companion: budget_variance_report_page.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Lines the ledger has no figure for are named, the totals say "Not known", and the page does not say that everything is within tolerance | `a missing figure is named, and nothing is called fine` in `test/features/budgeting/budget_comparison_test.dart` |
| More income than planned is green and more cost is red | `more income is green, more cost is red, and no budget says so` |
| It says that all items are within tolerance only when every line has a figure | `a complete budget inside its limits says so` |

**Exact source:** [apps/flutter/lib/features/budgeting/presentation/budget_variance_report_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/budgeting/presentation/budget_variance_report_page.dart)

**Git blob:** `bdbc3cbe3369c85560b9fc7e71e68b75eb2b3927` · 6369 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Budget variance tolerance versus incomplete coverage

### Ownership

This file owns Display existing comparison totals and tolerance list without implying all accounts were evaluated when coverage is incomplete.

### Does not own

This file does not own Account recognition, budget updates, source reads or financial actions.

### Invariants

Current page shows All items are within tolerance when itemsOutsideTolerance is empty. Add a qualification gate: the message needs full comparable coverage and the applied tolerance edition, not just an empty list.

### Integration

~~~text
Synthetic budget comparison result with original report cutoff and tolerance coverage
   ↓
Budget variance tolerance versus incomplete coverage
   ↓
Flutter budget variance summary
~~~

### Scalability

Use bounded visible rows and identify an intentionally partial result.

### Determinism

Do not order or compare mixed cuts/units as one complete view; preserve exact presented amounts.

### Resource safety

Keep simulation read-only and avoid fetching extra data to infer metadata.

### Errors

Show distinct loading, read error, no comparison, incomplete coverage, and verified no exceptions.

### Serialization

Retain existing totals and account-row formatting even when data is partial; new coverage state is opt-in.

### Testing

**Proposed; NotRun.** Render an empty exceptions list with one budget line awaiting actuals and verify no all-clear. Repeat with complete coverage and unchanged exact totals.
