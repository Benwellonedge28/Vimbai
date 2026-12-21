# Ownership

This file owns the interrupted claim contract for Api Server `idempotency/recovery`. The planned target `src/idempotency/recovery/interrupted_claim.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 3418.

Exact repository placement verified against [pinned master](../../../API-SERVER-DESIGN.md) line 3418 for `rust/apps/api-server/src/idempotency/recovery/interrupted_claim.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. For interrupted claim, validate the applicable idempotency / recovery interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

Reconciliation rule: A recovery evidence record keeps the supplied interruption observation distinct from any owner-supplied durable claim status; interrupted observation does not prove cancellation.

# Integration

```text
approved original business intent and durable owner evidence
   ↓
interrupted claim
   ↓
scope-bound command receipt and restart
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible interrupted claim work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic interrupted claim record reports observation Interrupted, owner status Pending; round-trip retains both without revoking or claiming durable ownership.

Case trace: [a04](../../../API-SERVER-ACCEPTANCE-175.md#a04).

Apply [A04](../../../API-SERVER-ACCEPTANCE-175.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
