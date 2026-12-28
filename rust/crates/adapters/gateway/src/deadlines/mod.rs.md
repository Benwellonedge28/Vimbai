# Ownership

This file owns the deadlines module surface contract for Gateway `deadlines`. The planned target `src/deadlines/mod.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 1639.

Exact planned location: [pinned master](../../RUST-GATEWAY-DESIGN.md) line 1639; design only, not implementation or execution evidence.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. Expose only the mapped local interfaces: `cancellation_context.rs`, `cancellation_propagation.rs`, `cancellation_verification.rs`, `client_disconnect.rs`, `commitment_boundary_binding.rs`, `deadline_propagation.rs`, `deadline_validation.rs`, `deadline_verification.rs`, `downstream_budget.rs`, `request_deadline.rs`, `shutdown_cancellation.rs`, `stream_cancellation.rs`, `timeout_classification.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: The deadline metadata surface distinguishes a reported requested deadline, downstream budget and observed timeout category; none establishes a completed effect. Exact direct child contracts: `deadline_propagation.rs`, `deadline_validation.rs`, `deadline_verification.rs`, `downstream_budget.rs`, `request_deadline.rs`, `timeout_classification.rs`.

# Integration

```text
original scoped operation and verified effect status
   ↓
deadlines module surface
   ↓
read-only outcome lookup and restart
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible deadlines module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An inert request records deadline D1 and a distinct timeout observation without an owner receipt; show the two records and leave owner effect unknown.

Apply [G04](../../GATEWAY-ACCEPTANCE-174.md#g04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
