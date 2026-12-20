# File companion: financial_ratios_page.dart

**Exact source:** [apps/flutter/lib/features/reporting/presentation/financial_ratios_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/reporting/presentation/financial_ratios_page.dart)

**Git blob:** `becaf0899ce6f894c15ac5fad91dfaa8ce2a744f` · 9319 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Financial ratios presentation with explicit coverage

### Ownership

This file owns Render ratios and exact money labels with distinction between unknown reading, zero and incomplete comparability.

### Does not own

This file does not own Recalculating ratios, choosing accounting policy, modifying network calls or executing financial effects.

### Invariants

Existing page uses N/A for null ratios and formats observed ratios to two display decimals; absent report or hasNoReadings shares the no-ratios view. Qualified output needs dataset coverage and period evidence to distinguish none applicable, not read, and incomplete.

### Integration

~~~text
Synthetic frozen ratio report and independent coverage state
   ↓
Financial ratios presentation with explicit coverage
   ↓
Flutter ratios panel and accessibility text
~~~

### Scalability

Only format already supplied per-section results; an omitted section must not certify an empty report.

### Determinism

Keep the pinned date range and currency, and round only for display; no rounded value becomes a stored measurement.

### Resource safety

Use local widget fixtures, bounded section formatting and no credential or API changes.

### Errors

Show unmapped or unfilled denominator as not available, invalid or incomplete as appropriate, never as numeric zero.

### Serialization

Retain existing locale chart and exact Money formatting; do not change ratio wire definitions in UI.

### Testing

**Proposed; NotRun.** Render verified zero, null N/A, and missing snapshot coverage fixtures for one period; check distinct user-facing status and exact working-capital rendering.
