# File companion: how_am_i_doing_page.dart

## As built, 2026-12-27

"That year" and "That quarter" are those of the Book. A period that was chosen starts on the day that was chosen; before 2026-12-27 it started on the first of the month whatever was chosen. Tested in "a chosen period starts on the day that was chosen" in `apps/flutter/test/features/progress/how_am_i_doing_test.dart`.

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| The difference from the days before is ahead, behind, or said to be unreadable. Since 2026-12-27 | `a difference is ahead, behind, or could not be read` in `apps/flutter/test/features/progress/how_am_i_doing_test.dart` |

**Exact source:** [apps/flutter/lib/features/progress/presentation/how_am_i_doing_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/progress/presentation/how_am_i_doing_page.dart)

**Git blob:** `a3c9400fab651704192c2b39aea9c5cec3d3aeb5` · 20089 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Progress report period and provisional readings

### Ownership

This file owns Own the local Flutter progress report period and provisional readings boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The screen supports an injected report date and reads measures and figures for the selected period. Keep measures with different source windows, and outstanding posting evidence, distinct from the figures before presenting a qualified progress comparison.

### Integration

~~~text
Synthetic local figures and measures with independently known period coverage
   ↓
Progress report period and provisional readings
   ↓
Flutter progress report presentation
~~~

### Scalability

Bound visible readings and list omitted sections explicitly.

### Determinism

Pin the chosen day and first day of the period for every presented reading; screen formatting cannot move the calculation cut.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Preserve existing exact figures, periods and provisional labels; no source type or API changes.

### Testing

**Proposed; NotRun.** Hold the selected date constant and give one stale measures snapshot and one matching figures snapshot with a draft amount. Figures stay provisional and measures are not silently combined.
