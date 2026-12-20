<!-- Src Actuals interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `actual_amount.rs`, `actual_basis.rs`, `actual_dimension_mapping.rs`, `actual_observation.rs`, `actual_period_mapping.rs`, `actual_quantity.rs`, `actual_snapshot.rs`, `actual_source.rs`, `actual_watermark.rs`, `reconciliation/mod.rs`, `sources/mod.rs`. The pinned owner design declares `src/actuals/mod.rs` at line 1599.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Actuals must retain source accounting basis, secure scope and exact receipt reference when posting is required. No forecast, payment instruction, caller-supplied figure or partial observation may silently become an actual. Expose declared child interfaces: `actual_amount.rs`, `actual_basis.rs`, `actual_dimension_mapping.rs`, `actual_observation.rs`, `actual_period_mapping.rs`, `actual_quantity.rs`, `actual_snapshot.rs`, `actual_source.rs`, `actual_watermark.rs`, `reconciliation/`, `sources/`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `actual_amount.rs`, `actual_basis.rs`, `actual_dimension_mapping.rs`, `actual_observation.rs`, `actual_period_mapping.rs`, `actual_quantity.rs`, `actual_snapshot.rs`, `actual_source.rs`, `actual_watermark.rs`, `reconciliation/mod.rs`, `sources/mod.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Accounting actuals and ledger receipt evidence
   ↓
Src Actuals interface composition
   ↓
budget comparison and qualified projections
~~~

# Scalability

No semantic limit is imposed on eligible actuals module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualUnverified`, `CoverageMissing`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceOwner`, `ActualSnapshot`, `SourceRecordId`, `Currency`, `AsOf`, `PostingReceipt`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 approved budget, USD 70 qualified actual and USD 20 unverified receipt give USD 70 verified actual and a separate pending USD 20, not USD 90. For this module, compare closure over `actual_amount.rs`, `actual_basis.rs`, `actual_dimension_mapping.rs`, `actual_observation.rs`, `actual_period_mapping.rs`, `actual_quantity.rs`, `actual_snapshot.rs`, `actual_source.rs`, `actual_watermark.rs`, `reconciliation/mod.rs`, `sources/mod.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
