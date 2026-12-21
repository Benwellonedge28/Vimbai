# Ownership

This file owns the retry module surface contract for Gateway `retry`. The planned target `src/retry/mod.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 1606.

Exact repository placement verified against [pinned master](../../RUST-GATEWAY-DESIGN.md) line 1606 for `rust/crates/adapters/gateway/src/retry/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. Expose only the mapped local interfaces: `idempotency_requirement.rs`, `operation_semantics_binding.rs`, `retry_budget.rs`, `retry_context.rs`, `retry_deadline.rs`, `retry_delay_binding.rs`, `retry_eligibility.rs`, `retry_requirement.rs`, `retry_verification.rs`, `uncertain_commit_guard.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Expose the ten child interfaces as descriptions of retry context and evidence; preserve separately reported original operation identity, attempt observation and result status without creating a new operation.

Exact direct planned child contracts: `idempotency_requirement.rs.md`, `operation_semantics_binding.rs.md`, `retry_budget.rs.md`, `retry_context.rs.md`, `retry_deadline.rs.md`, `retry_delay_binding.rs.md`, `retry_eligibility.rs.md`, `retry_requirement.rs.md`, `retry_verification.rs.md`, `uncertain_commit_guard.rs.md`.

# Integration

```text
original scoped operation and verified effect status
   ↓
retry module surface
   ↓
read-only outcome lookup and restart
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible retry module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic descriptor records operation O, two attempt observations and owner outcome Unknown; readback retains O and Unknown without yielding a replacement operation or claiming a failed financial effect.

Case trace: [g04](../../GATEWAY-ACCEPTANCE-174.md#g04).

Apply [G04](../../GATEWAY-ACCEPTANCE-174.md#g04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
