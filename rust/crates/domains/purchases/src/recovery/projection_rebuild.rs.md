<!-- Purchases projection rebuild contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the projection rebuild contract for Purchases `recovery`. The planned target `src/recovery/projection_rebuild.rs` appears in the pinned master at source line 2638.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

A supplier bill or receipt already applied is reconciled through original operation, never repeated. Equal totals without supplier linkage are insufficient for migration. For projection rebuild, distinguish not-run, incomplete, verified empty and observed result. Pin original inputs and disclose only authorized evidence

# Integration

~~~text
scoped purchase revision and original owner receipt
   ↓
Purchases projection rebuild contract
   ↓
safe restart and cutover
~~~

# Scalability

No semantic limit is imposed on eligible projection rebuild work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CommitUnknown`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `original_operation_id`, `scope_ref`, `supplier_id`, `posting_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): A lost response after a durable payable causes lookup of original receipt, and the supplier balance is not applied twice. Exercise the archived projection rebuild invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
