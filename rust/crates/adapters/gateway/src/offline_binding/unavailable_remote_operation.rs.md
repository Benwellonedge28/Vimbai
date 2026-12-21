# Ownership

This file owns the unavailable remote operation contract for Gateway `offline_binding`. The planned target `src/offline_binding/unavailable_remote_operation.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 1900.

Exact planned location: [pinned master](../../RUST-GATEWAY-DESIGN.md) line 1900; design only, not implementation or execution evidence.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. Preserve a pending or unsupported business outcome without trying other destinations or changing operation identity. A configured route is not availability.

Reconciliation rule: A historical record of unavailable remote work is distinct from accepted, refused or executed operation states.

# Integration

```text
original scoped operation and verified effect status
   ↓
unavailable remote operation
   ↓
read-only outcome lookup and restart
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible unavailable remote operation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic remote operation observation is unavailable with no receipt; do not classify it as applied or cancelled.

Apply [G04](../../GATEWAY-ACCEPTANCE-174.md#g04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
