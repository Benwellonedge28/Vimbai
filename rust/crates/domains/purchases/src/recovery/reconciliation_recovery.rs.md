<!-- Purchases reconciliation recovery contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the reconciliation recovery contract for Purchases `recovery`. The planned target `src/recovery/reconciliation_recovery.rs` appears in the pinned master at source line 2637.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

A supplier bill or receipt already applied is reconciled through original operation, never repeated. Equal totals without supplier linkage are insufficient for migration. For reconciliation recovery, preserve scoped original identity and verified checkpoints. Resolve uncertain writes via independent durable owner outcomes; recovered data does not confer current write authority

# Integration

~~~text
scoped purchase revision and original owner receipt
   ↓
Purchases reconciliation recovery contract
   ↓
safe restart and cutover
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CommitUnknown`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `original_operation_id`, `scope_ref`, `supplier_id`, `posting_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): A lost response after a durable payable causes lookup of original receipt, and the supplier balance is not applied twice. Exercise the archived reconciliation recovery invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
