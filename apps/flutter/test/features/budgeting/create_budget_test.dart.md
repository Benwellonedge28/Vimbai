# File companion: create_budget_test.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The large budget is compared with a figure read from the general ledger since 2026-12-27. The test used to hand the figure in itself.

**Exact source:** [apps/flutter/test/features/budgeting/create_budget_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/budgeting/create_budget_test.dart)

**Git blob:** `21b1ef9a88f39e450a983e84727b6f8bd79b11e7` · 12089 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Create budget test readback acceptance

### Ownership

This file owns the isolated compatibility checks for create budget test. The pinned source anchor is `apps/flutter/test/features/budgeting/create_budget_test.dart`, line 129. Preserve its existing compatibility behavior.

### Does not own

This file does not own business writes, financial calculation policy, Accounting decisions, Ledger posting, or provider settlement.

### Invariants

Budget table migration retains exact strings and original definition identity; a bad row cannot silently become zero.

### Integration

~~~text
Synthetic scope-specific input and qualified owner outcomes
   ↓
Create budget test readback acceptance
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

**Proposed; NotRun.** Isolated application acceptance: Migrate a legacy thirty-digit scoped figure and a malformed amount; preserve valid digits and separately flag malformed row rather than applying default.
