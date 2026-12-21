# Ownership

This file owns the idempotency / resolution module surface contract for Api Server `idempotency/resolution`. The planned target `src/idempotency/resolution/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 3409.

Exact repository placement verified against [pinned master](../../../API-SERVER-DESIGN.md) line 3409 for `rust/apps/api-server/src/idempotency/resolution/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. Expose only mapped local interfaces: `commitment_lookup.rs`, `completed_operation.rs`, `conflicting_request.rs`, `pending_operation.rs`, `uncertain_operation.rs`. Imports perform no work and confer no authority.

Reconciliation rule: Expose completed_operation, pending_operation, conflicting_request, uncertain_operation and commitment_lookup as five report descriptors; their result statuses cannot be collapsed into one execution result.

Exact direct planned child contracts: `commitment_lookup.rs.md`, `completed_operation.rs.md`, `conflicting_request.rs.md`, `pending_operation.rs.md`, `uncertain_operation.rs.md`.

# Integration

```text
approved original business intent and durable owner evidence
   ↓
idempotency / resolution module surface
   ↓
scope-bound command receipt and restart
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible idempotency / resolution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Supply five inert descriptors with distinct supplied observations and no owner receipt for the pending and uncertain records; catalogue inspection retains all five and the two absent references, and performs no lookup or operation.

Case trace: [a04](../../../API-SERVER-ACCEPTANCE-175.md#a04).

Apply [A04](../../../API-SERVER-ACCEPTANCE-175.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
