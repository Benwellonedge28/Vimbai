# File companion: supplier_account_test.dart

**Exact source:** [apps/flutter/test/features/payables/supplier_account_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/payables/supplier_account_test.dart)

**Git blob:** `7cb10bf3494f76de4cf80231b4234ff198293253` · 14581 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Supplier account test readback acceptance

### Ownership

This file owns the isolated compatibility checks for supplier account test. The pinned source anchor is `apps/flutter/test/features/payables/supplier_account_test.dart`, line 423. Preserve its existing compatibility behavior.

### Does not own

This file does not own business writes, financial calculation policy, Accounting decisions, Ledger posting, or provider settlement.

### Invariants

Supplier account fetch failure keeps last good snapshot visibly dated rather than switching to an authoritative empty state.

### Integration

~~~text
Synthetic scope-specific input and qualified owner outcomes
   ↓
Supplier account test readback acceptance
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

**Proposed; NotRun.** Isolated application acceptance: Fake entries for supplier A at D1 and fail D2; show unavailable D2 and do not leak a D2 response from supplier B into A.
