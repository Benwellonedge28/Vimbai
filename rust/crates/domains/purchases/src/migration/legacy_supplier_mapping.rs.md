<!-- Purchases legacy supplier mapping contract; planned design only, no implementation claimed. -->

# Ownership

This file owns Owns the scoped legacy supplier mapping administrative evidence boundary in migration; reconcile its original source and edition.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity; no live communications, procurement execution or stock/financial effects.

# Invariants

A supplier bill or receipt already applied is reconciled through original operation, never repeated. Equal totals without supplier linkage are insufficient for migration. For legacy supplier mapping, retain exact amount and unit, original transaction ID and owner evidence. Match only independently supported quantities/amounts and do not infer commitment from transport

# Integration

~~~text
scoped purchase revision and original owner receipt
   ↓
Purchases legacy supplier mapping contract
   ↓
safe restart and cutover
~~~

# Scalability

No semantic limit is imposed on eligible legacy supplier mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results. Use the scoped legacy supplier mapping key as the resume lower bound and mark incomplete output

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CommitUnknown`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `original_operation_id`, `scope_ref`, `supplier_id`, `posting_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** At the legacy supplier mapping boundary, exercise Rev176 P02 with both its qualified proof and one wrong-scope or missing proof of the same type. Capture original result and explicit no-effect evidence; NotRun
