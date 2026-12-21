<!-- Budgeting operational actual reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the operational actual reference contract for Budgeting `actuals/sources`. The planned target `src/actuals/sources/operational_actual_reference.rs` appears in the pinned master at source line 1614.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Actuals must retain source accounting basis, secure scope and exact receipt reference when posting is required. No forecast, payment instruction, caller-supplied figure or partial observation may silently become an actual. Operational actual reference preserves units, exact amount and qualified rule. Missing or mismatched basis and zero denominator are explicit typed outcomes.

# Integration

~~~text
Accounting actuals and ledger receipt evidence
   ↓
Budgeting operational actual reference contract
   ↓
budget comparison and qualified projections
~~~

# Scalability

No semantic limit is imposed on eligible operational actual reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualUnverified`, `CoverageMissing`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `ActualSnapshot`, `SourceRecordId`, `Currency`, `AsOf`, `PostingReceipt`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** USD 100 approved budget, USD 70 qualified actual and USD 20 unverified receipt give USD 70 verified actual and a separate pending USD 20, not USD 90. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for operational actual reference from another Book or owner revision. The current operational actual reference evidence must not qualify, even with equal values; neither record is rewritten.
