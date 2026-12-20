# File companion: household_amounts_are_exact_test.dart

**Exact source:** [apps/flutter/test/features/household_finance/household_amounts_are_exact_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/household_finance/household_amounts_are_exact_test.dart)

**Git blob:** `4c9c94a7353e568a9eeb069d633c9fae1d3343b0` · 3444 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Household amounts are exact test readback acceptance

### Ownership

This file owns the isolated compatibility checks for household amounts are exact test. The pinned source anchor is `apps/flutter/test/features/household_finance/household_amounts_are_exact_test.dart`, line 83. Preserve its existing compatibility behavior.

### Does not own

This file does not own business writes, financial calculation policy, Accounting decisions, Ledger posting, or provider settlement.

### Invariants

Invalid text in Household draft amount must be rejected locally and not normalized to zero.

### Integration

~~~text
Synthetic scope-specific input and qualified owner outcomes
   ↓
Household amounts are exact test readback acceptance
   ↓
Isolated assertions for the application readback
~~~

### Scalability

Use bounded synthetic cases and report incomplete scope rather than silently omitting records.

### Determinism

Pin source revision, business cutoff and identifiers. Compare exact values and stable identity without relying on actual wall clock.

### Resource safety

Use isolated test data and qualified in-process providers. Never invoke external effects or alter shared owner state.

### Errors

Distinguish source unavailable, bad evidence, and legitimate zero or empty results. Preserve owner-state distinctions when the fixture fails.

### Serialization

Compare exact values, explicit absence, owned statuses and scoped identifiers across the existing test boundary.

### Testing

**Proposed; NotRun.** Isolated application acceptance: Enter malformed '4..2'; inspect fake transport sees zero requests, then enter valid 0 and retain explicit zero subject to existing validation.
