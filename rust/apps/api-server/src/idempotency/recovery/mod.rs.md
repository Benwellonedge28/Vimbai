# Ownership

This file owns the idempotency / recovery module surface contract for Api Server `idempotency/recovery`. The planned target `src/idempotency/recovery/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 3417.

Exact repository placement verified against [pinned master](../../../API-SERVER-DESIGN.md) line 3417 for `rust/apps/api-server/src/idempotency/recovery/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. Expose only mapped local interfaces: `claim_reconciliation.rs`, `interrupted_claim.rs`, `lost_response.rs`, `recovery_verification.rs`. Imports perform no work and confer no authority.

Reconciliation rule: Expose interrupted_claim, lost_response, claim_reconciliation and recovery_verification descriptors without turning their observations into a recovery execution outcome.

Exact direct planned child contracts: `claim_reconciliation.rs.md`, `interrupted_claim.rs.md`, `lost_response.rs.md`, `recovery_verification.rs.md`.

# Integration

```text
approved original business intent and durable owner evidence
   ↓
idempotency / recovery module surface
   ↓
scope-bound command receipt and restart
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible idempotency / recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Supply four synthetic report descriptors with one recovery verification NotRun and another lost-response Unknown; façade inspection preserves the independent markers and emits no command.

Case trace: [a04](../../../API-SERVER-ACCEPTANCE-175.md#a04).

Apply [A04](../../../API-SERVER-ACCEPTANCE-175.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
