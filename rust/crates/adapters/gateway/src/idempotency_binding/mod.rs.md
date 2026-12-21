# Ownership

This file owns the idempotency binding module surface contract for Gateway `idempotency_binding`. The planned target `src/idempotency_binding/mod.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 1580.

Exact repository placement verified against pinned master line 1580; planned design only, not implementation evidence.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. Expose only the mapped local interfaces: `conflicting_request_binding.rs`, `duplicate_request_binding.rs`, `existing_outcome_binding.rs`, `idempotency_key_extraction.rs`, `idempotency_verification.rs`, `operation_identity_binding.rs`, `operation_scope_binding.rs`, `request_fingerprint_binding.rs`, `uncertain_outcome_binding.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Expose original-operation identity, representation evidence and independent outcome record interfaces without retrying any operation.

# Integration

```text
original scoped operation and verified effect status
   ↓
idempotency binding module surface
   ↓
read-only outcome lookup and restart
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible idempotency binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two report records share display value but have different operation IDs; only a matching independent receipt can qualify one.

Apply [G04](../../GATEWAY-ACCEPTANCE-174.md#g04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
