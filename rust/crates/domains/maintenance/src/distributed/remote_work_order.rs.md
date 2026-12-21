# Ownership

This file owns the remote work order contract for Maintenance `distributed`. The planned target `src/distributed/remote_work_order.rs` appears in the [pinned master](../../MAINTENANCE-DESIGN.md) at source line 3048.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Preserve scoped component identities and accepted inspection outcomes. Resolve original writes without duplicate stock or accounting effects and block cross-link migration. For remote work order, preserve exact asset or work-order scope and evidence edition. Administrative records do not control equipment; an unresolved inspection or quality finding remains open.

Remote accepted intake must retain original scoped work-order identity; a missing remote business receipt cannot be projected as applied.

# Integration

```text
versioned work-order history and verified operation receipts
   ↓
remote work order
   ↓
scoped migration and restart
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible remote work order work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_order_id`, `target_order_id`, `original_operation_id`, `asset_scope`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A furniture service record with operation K has accepted envelope but lost reply. Lookup K returns one original receipt; if lookup is unknown, keep status pending.

Apply [M02](../../MAINTENANCE-ACCEPTANCE-176.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
