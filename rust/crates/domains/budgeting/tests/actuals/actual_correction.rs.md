<!-- Actual Correction evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the actual correction verification fixture for Budgeting `tests/actuals`. The pinned owner design declares `tests/actuals/actual_correction.rs` at line 3432.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Actuals must retain source accounting basis, secure scope and exact receipt reference when posting is required. No forecast, payment instruction, caller-supplied figure or partial observation may silently become an actual. Use an isolated scoped fixture for actual correction. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

# Integration

~~~text
Accounting actuals and ledger receipt evidence
   ↓
Actual Correction evidence boundary
   ↓
budget comparison and qualified projections
~~~

# Scalability

No semantic limit is imposed on eligible actual correction work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualUnverified`, `CoverageMissing`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `ActualSnapshot`, `SourceRecordId`, `Currency`, `AsOf`, `PostingReceipt`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** USD 100 approved budget, USD 70 qualified actual and USD 20 unverified receipt give USD 70 verified actual and a separate pending USD 20, not USD 90. At the actual correction boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Use an isolated scoped fixture for actual correction. Compare the independent source result, not an inferred write.
