# Ownership

This file owns the request fingerprint contract for Api Server `idempotency`. The planned target `src/idempotency/request_fingerprint.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at source line 3402.

Exact repository placement verified against [pinned master](../../API-SERVER-DESIGN.md) line 3402 for `rust/apps/api-server/src/idempotency/request_fingerprint.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. For request fingerprint, validate the applicable idempotency interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

Reconciliation rule: Keep supplied opaque comparison identifier distinct from original operation identifier and reported owner outcome; the representation contract does not define computation of a fingerprint or perform a comparison against live requests.

# Integration

```text
approved original business intent and durable owner evidence
   ↓
request fingerprint
   ↓
scope-bound command receipt and restart
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible request fingerprint work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two inert descriptors share an owner outcome Unknown but carry distinct supplied comparison references F1 and F2; round-trip retains F1 and F2 and does not create an owner outcome.

Case trace: [a04](../../API-SERVER-ACCEPTANCE-175.md#a04).

Apply [A04](../../API-SERVER-ACCEPTANCE-175.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
