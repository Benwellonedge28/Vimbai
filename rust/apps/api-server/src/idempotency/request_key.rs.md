# Ownership

This file owns the request key contract for Api Server `idempotency`. The planned target `src/idempotency/request_key.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at source line 3400.

Exact repository placement verified against [pinned master](../../API-SERVER-DESIGN.md) line 3400 for `rust/apps/api-server/src/idempotency/request_key.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. For request key, validate the applicable idempotency interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

Reconciliation rule: The planned request-key metadata companion preserves supplied opaque request reference separately from owner operation identity and status; absent request metadata does not imply a new operation.

# Integration

```text
approved original business intent and durable owner evidence
   ↓
request key
   ↓
scope-bound command receipt and restart
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible request key work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An inert record omits request reference and one supplies K1, both record original operation O1 and outcome Unknown; the report distinguishes absent and present reference without allocating any key or retrying anything.

Case trace: [a04](../../API-SERVER-ACCEPTANCE-175.md#a04).

Apply [A04](../../API-SERVER-ACCEPTANCE-175.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
