# Ownership

This file owns the reliability / circuit breaker module surface contract for Gateway `reliability/circuit_breaker`. The planned target `src/reliability/circuit_breaker/mod.rs` appears in the [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 1757.

Exact repository placement verified against pinned master line 1757; planned design only, not implementation evidence.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. Expose only the mapped local interfaces: `breaker_admission.rs`, `breaker_policy_binding.rs`, `breaker_state.rs`, `breaker_verification.rs`, `recovery_probe.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Expose observed breaker state, policy reference, qualification and recovery evidence as separate descriptive records only.

# Integration

```text
original scoped operation and verified effect status
   ↓
reliability / circuit breaker module surface
   ↓
read-only outcome lookup and restart
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible reliability / circuit breaker module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An inert report dependency shows degraded state and a pending recovery observation; do not infer healthy or alter state.

Apply [G04](../../../GATEWAY-ACCEPTANCE-174.md#g04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
