<!-- Transaction requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the transaction requirements contract for Purchases `persistence`. The pinned owner design declares `src/persistence/transaction_requirements.rs` at line 2250.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

A supplier bill or receipt already applied is reconciled through original operation, never repeated. Equal totals without supplier linkage are insufficient for migration. For transaction requirements, carry persistence data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
scoped purchase revision and original owner receipt
   ↓
Transaction requirements
   ↓
safe restart and cutover
~~~

# Scalability

No semantic limit is imposed on eligible transaction requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `supplier_id`, `posting_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A lost response after a durable payable causes lookup of original receipt, and the supplier balance is not applied twice. For transaction requirements, run the following synthetic assertion without contacting real owners or providers: Give two revisions identical totals but different qualified source rows. Replay the original cut without mixing rows from the newer cut.
