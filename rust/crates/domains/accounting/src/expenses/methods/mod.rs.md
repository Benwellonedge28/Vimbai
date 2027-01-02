<!-- Src Expenses Methods interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `activity_based.rs`, `job_costing.rs`, `process_costing.rs`, `standard_costing.rs`. The pinned owner design declares `src/expenses/methods/mod.rs` at line 1170.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Costing owns attribution results and Calculations owns formulas. Accounting qualifies expense meaning, recognition and period without recomputing another cost engine. Preserve source, residual and exact amounts; no posted status without receipt. Expose declared child interfaces: `activity_based.rs`, `job_costing.rs`, `process_costing.rs`, `standard_costing.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `activity_based.rs`, `job_costing.rs`, `process_costing.rs`, `standard_costing.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved Costing evidence and Accounting policy
   ↓
Src Expenses Methods interface composition
   ↓
recognized expense and reporting projections
~~~

# Scalability

No semantic limit is imposed on eligible expenses / methods module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisMissing`, `UnreconciledAmount`, `RecognitionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CostObjectId`, `SourceRef`, `Currency`, `MethodEdition`, `AccountingBasis`, `Amount`, `Unassigned`, `PostingReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 100 pool has USD 80 evidenced allocations and USD 20 unassigned. Preserve all amounts and do not recognize a fabricated USD 20 allocation. For this module, compare closure over `activity_based.rs`, `job_costing.rs`, `process_costing.rs`, `standard_costing.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

## As built, 2027-01-02

Built in `expenses/methods.rs`. Tested by `the_methods_are_shared_not_copied`.
