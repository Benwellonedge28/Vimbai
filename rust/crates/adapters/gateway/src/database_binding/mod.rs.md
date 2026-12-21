# Ownership

This file owns the database binding module surface contract for Gateway `database_binding`. The planned target `src/database_binding/mod.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2367.

Exact planned placement: [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2367; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. Expose only the mapped local interfaces: `commitment_receipt_binding.rs`, `database_gateway_verification.rs`, `operation_identity_binding.rs`, `storage_failure_binding.rs`, `storage_scope_reference.rs`, `uncertain_commitment_binding.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Database binding catalogue retains operation identity, storage scope and independently reported commitment reference as distinct evidence types. Direct child contracts: `commitment_receipt_binding.rs`, `database_gateway_verification.rs`, `operation_identity_binding.rs`, `storage_failure_binding.rs`, `storage_scope_reference.rs`, `uncertain_commitment_binding.rs`.

# Integration

```text
original scoped operation and verified effect status
   ↓
database binding module surface
   ↓
read-only outcome lookup and restart
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible database binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture operation Q and scope B exist but no database receipt; readback displays both references and commitment unknown.

Apply [G04](../../GATEWAY-ACCEPTANCE-174.md#g04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
