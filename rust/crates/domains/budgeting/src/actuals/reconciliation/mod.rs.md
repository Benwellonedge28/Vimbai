<!-- Src Actuals Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `actual_completeness.rs`, `actual_correction.rs`, `actual_currency_validation.rs`, `actual_reconciliation_evidence.rs`, `actual_scope_validation.rs`. The pinned owner design declares `src/actuals/reconciliation/mod.rs` at line 1619.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Actuals must retain source accounting basis, secure scope and exact receipt reference when posting is required. No forecast, payment instruction, caller-supplied figure or partial observation may silently become an actual. Expose declared child interfaces: `actual_completeness.rs`, `actual_correction.rs`, `actual_currency_validation.rs`, `actual_reconciliation_evidence.rs`, `actual_scope_validation.rs`. Importing them does not authorize a mutation. Expose each previously verified child interface only in its declared role: `actual_completeness.rs`, `actual_correction.rs`, `actual_currency_validation.rs`, `actual_reconciliation_evidence.rs`, `actual_scope_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
Accounting actuals and ledger receipt evidence
   ↓
Src Actuals Reconciliation module boundary
   ↓
budget comparison and qualified projections
~~~

# Scalability

No semantic limit is imposed on eligible actuals / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualUnverified`, `CoverageMissing`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `ActualSnapshot`, `SourceRecordId`, `Currency`, `AsOf`, `PostingReceipt`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 approved budget, USD 70 qualified actual and USD 20 unverified receipt give USD 70 verified actual and a separate pending USD 20, not USD 90. In a synthetic composition fixture, import each previously qualified child (`actual_completeness.rs`, `actual_correction.rs`, `actual_currency_validation.rs`, `actual_reconciliation_evidence.rs`, `actual_scope_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
