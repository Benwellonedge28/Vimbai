<!-- Purchases failure classification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the failure classification contract for Purchases `resilience`. The planned target `src/resilience/failure_classification.rs` appears in the pinned master at source line 2604.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

A supplier bill or receipt already applied is reconciled through original operation, never repeated. Equal totals without supplier linkage are insufficient for migration. For failure classification, carry resilience data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome

# Integration

~~~text
scoped purchase revision and original owner receipt
   ↓
Purchases failure classification contract
   ↓
safe restart and cutover
~~~

# Scalability

No semantic limit is imposed on eligible failure classification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CommitUnknown`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `original_operation_id`, `scope_ref`, `supplier_id`, `posting_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): A lost response after a durable payable causes lookup of original receipt, and the supplier balance is not applied twice. Exercise the archived failure classification invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
