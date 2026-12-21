# Ownership

This file owns the chunked upload contract for Api Server `uploads`. The planned target `src/uploads/chunked_upload.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at source line 3581.

Exact planned placement: [pinned master](../../API-SERVER-DESIGN.md) at source line 3581; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Only registered scoped exchange, with no arbitrary external destinations or commands. Transfer completion and outbox acknowledgement are not owner application. Recheck access at resume and delivery. For chunked upload, pin permitted projection, revision and cursor or range. Transport and materialization statuses are not proof of receiver effect.

Reconciliation rule: Chunk representation records identified staged pieces and incomplete assembly explicitly; receiving chunks is not issuance or commitment.

# Integration

```text
authorized peer, document and delivery projection
   ↓
chunked upload
   ↓
staged exchange and independently qualified application
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible chunked upload work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransferIncomplete`, `DestinationUnapproved`, `RevokedAudience`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `upload_id`, `original_operation_id`, `checkpoint`, `projection_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fake three-piece artifact has pieces A/B staged, C missing; report staged two and incomplete aggregate.

Apply [A05](../../API-SERVER-ACCEPTANCE-175.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
