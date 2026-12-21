# Ownership

This file owns the downloads module surface contract for Api Server `downloads`. The planned target `src/downloads/mod.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at pinned source line 3595.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Only registered scoped exchange, with no arbitrary external destinations or commands. Transfer completion and outbox acknowledgement are not owner application. Recheck access at resume and delivery. Expose only mapped local interfaces: `cancellation.rs`, `content_reference.rs`, `content_stream.rs`, `download_authorization.rs`, `download_checkpoint.rs`, `download_request.rs`, `download_verification.rs`, `integrity_metadata.rs`, `range_request.rs`. Imports perform no work and confer no authority.

Download coordinator preserves progress, independent refusal and final completion as separate outcomes.

# Integration

```text
authorized peer, document and delivery projection
   ↓
downloads module surface
   ↓
staged exchange and independently qualified application
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible downloads module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransferIncomplete`, `DestinationUnapproved`, `RevokedAudience`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `upload_id`, `original_operation_id`, `checkpoint`, `projection_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Request a valid three-chunk inert transfer and stop after two with changed eligibility. Overall download remains interrupted with readable prior local checkpoint, no third chunk and no owner status mutation.

Shared acceptance context: Apply [A05](../../API-SERVER-ACCEPTANCE-175.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
