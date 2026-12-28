# File companion: payables_test.dart

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Tests of the payables service and screen.

| Rule | Where it is tested |
| --- | --- |
| A refund is sent for a supplier who was paid too much | `money a supplier pays back can be recorded when they were paid too much` |

**Exact source:** [apps/flutter/test/features/payables/payables_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/payables/payables_test.dart)

**Git blob:** `f4e96fc5aa6c2451d34626126245bc4a3d488067` · 9359 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Payables test readback acceptance

### Ownership

This file owns the isolated compatibility checks for payables test. The pinned source anchor is `apps/flutter/test/features/payables/payables_test.dart`, line 242. Preserve its existing compatibility behavior.

### Does not own

This file does not own business writes, financial calculation policy, Accounting decisions, Ledger posting, or provider settlement.

### Invariants

Operational payable total and Accounting control observation are independent evidence with exact scope and cutoff.

### Integration

~~~text
Synthetic scope-specific input and qualified owner outcomes
   ↓
Payables test readback acceptance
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

**Proposed; NotRun.** Isolated application acceptance: Vendor list USD100 versus control USD99 at same cutoff; retain both values and discrepancy without plugging one silently.
