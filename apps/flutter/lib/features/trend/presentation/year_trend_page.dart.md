# File companion: year_trend_page.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The year is the financial year of the Book. When the engine cannot tell it, the page says so.

| Rule | Where it is tested |
| --- | --- |
| The year is the financial year of the Book | `apps/flutter/test/features/trend/year_trend_test.dart` |

**Exact source:** [apps/flutter/lib/features/trend/presentation/year_trend_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/trend/presentation/year_trend_page.dart)

**Git blob:** `8b960f1a143ec2bf83ae8d0b37788a37e9c2e6e6` · 8379 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Trend preserves unread month and partial-year qualification

### Ownership

This file owns Own the local Flutter trend preserves unread month and partial-year qualification boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The year view retains each unread month and withholds qualified year total when a month is unread. A complete reported zero month is distinct from unread; restored late source evidence creates a new comparable edition.

### Integration

~~~text
Synthetic month outcomes at pinned day/year cutoff
   ↓
Trend preserves unread month and partial-year qualification
   ↓
Local year-trend display
~~~

### Scalability

Bound the current calendar-year series and explicitly report unread coverage.

### Determinism

Use the selected calendar and fixed year-to-date cutoff; no current wall clock during fixtures.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Keep exact month amounts and unread count; a new January-to-date total follows full coverage only.

### Testing

**Proposed; NotRun.** Pin June 15, make April unread and May verified zero, then re-read April. Only the complete same-cut series may show the full year-to-date total.
