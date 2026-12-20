# File companion: currency_exposure_page.dart

**Exact source:** [apps/flutter/lib/features/accounting/presentation/currency_exposure_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/presentation/currency_exposure_page.dart)

**Git blob:** `20a984e8552ec86cff8fbaa78cf1d6be0c0e7672` · 7460 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Currency exposure empty-screen qualification

### Ownership

This file owns Show distinct no-reading, unknown-coverage and verified-empty states without changing existing valid exposure cards.

### Does not own

This file does not own Network fetch behavior, posting or applying payments, exchange-rate selection, or authority.

### Invariants

The current quiet branch says everything is in the base currency when report.isQuiet is true; proposed qualified messaging needs complete owner coverage and a known base currency before making that assertion.

### Integration

~~~text
Given CurrencyExposureReport plus independent coverage state
   ↓
Currency exposure empty-screen qualification
   ↓
Flutter exposure display and screen-reader summary
~~~

### Scalability

Keep lists bounded and clearly mark partial coverage when provided.

### Determinism

Use fixed report edition and compare each amount with its own native currency; UI refresh state cannot fabricate completeness.

### Resource safety

Reuse given model; do not read credentials or modify API calls; all acceptance fixtures are local.

### Errors

Render error, null/unavailable, partial and verified-empty distinctly; never add hidden assumptions.

### Serialization

Consume the existing report model and add independent coverage state at presentation layer without changing owner wire types.

### Testing

**Proposed; NotRun.** Widget fixtures with identical empty arrays but different coverage show unknown, partial and quiet separately. Existing unmatched movement still appears as evidence only.
