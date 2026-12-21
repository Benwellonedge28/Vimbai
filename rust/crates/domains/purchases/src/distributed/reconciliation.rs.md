# Ownership

This file owns the reconciliation contract for Purchases `distributed`. The planned target `src/distributed/reconciliation.rs` appears in the [pinned master](../../PURCHASES-DESIGN.md) at source line 2553.

Exact planned placement: [pinned master](../../PURCHASES-DESIGN.md) at source line 2553; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

A supplier bill or receipt already applied is reconciled through original operation, never repeated. Equal totals without supplier linkage are insufficient for migration. For reconciliation, retain exact amount and unit, original transaction ID and owner evidence. Match only independently supported quantities/amounts and do not infer commitment from transport.

Reconciliation rule: A reconciled read-side purchase view reports each replica's draft and receipt references independently until the owning evidence agrees.

# Integration

```text
scoped purchase revision and original owner receipt
   ↓
reconciliation
   ↓
safe restart and cutover
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `supplier_id`, `posting_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic office supply draft views report the same source ID, one with order receipt R1 and the other missing receipt; report incomplete reconciliation instead of fabricating a second order.

Apply [P02](../../PURCHASES-ACCEPTANCE-176.md#p02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
