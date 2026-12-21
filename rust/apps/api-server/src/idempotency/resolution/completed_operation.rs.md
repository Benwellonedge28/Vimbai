# Ownership

This file owns the completed operation contract for Api Server `idempotency/resolution`. The planned target `src/idempotency/resolution/completed_operation.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 3410.

Exact repository placement verified against [pinned master](../../../API-SERVER-DESIGN.md) line 3410 for `rust/apps/api-server/src/idempotency/resolution/completed_operation.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. For completed operation, validate the applicable idempotency / resolution interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

Reconciliation rule: A completed-operation display record distinguishes a supplied completion observation from the corresponding owner evidence reference; missing evidence is explicit.

# Integration

```text
approved original business intent and durable owner evidence
   ↓
completed operation
   ↓
scope-bound command receipt and restart
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible completed operation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an inert completion-labelled record with absent evidence to a record with supplied owner evidence E7; output retains completion labels and distinct evidence presence without inferring completion proof on the first.

Case trace: [a04](../../../API-SERVER-ACCEPTANCE-175.md#a04).

Apply [A04](../../../API-SERVER-ACCEPTANCE-175.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
