# Ownership

This file owns the response receipt contract for Api Server `idempotency`. The planned target `src/idempotency/response_receipt.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at source line 3406.

Exact repository placement verified against [pinned master](../../API-SERVER-DESIGN.md) line 3406 for `rust/apps/api-server/src/idempotency/response_receipt.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. For response receipt, maintain exact currency and amount, original record and scoped receipt kind; only the owner confirms settlement, applied allocation or posting.

Reconciliation rule: As a future split companion of active flat idempotency.rs, preserve response-receipt kind, owner operation reference and supplied exact amount as independent metadata; a response observation is not settlement evidence.

# Integration

```text
approved original business intent and durable owner evidence
   ↓
response receipt
   ↓
scope-bound command receipt and restart
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible response receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Inert response R1 records transport acceptance and owner receipt absent, while R2 is supplied with owner receipt reference E1; readback retains each evidence kind without inferring posting from R1 or changing a ledger.

Case trace: [a04](../../API-SERVER-ACCEPTANCE-175.md#a04).

Apply [A04](../../API-SERVER-ACCEPTANCE-175.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
