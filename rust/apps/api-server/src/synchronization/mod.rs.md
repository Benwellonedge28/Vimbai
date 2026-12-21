# Ownership

This file owns the synchronization module surface contract for Api Server `synchronization`. The planned target `src/synchronization/mod.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at source line 3920.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:3920](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L3920).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Only registered scoped exchange, with no arbitrary external destinations or commands. Transfer completion and outbox acknowledgement are not owner application. Recheck access at resume and delivery. Expose only mapped local interfaces: `checkpoint_binding.rs`, `conflict_outcome_binding.rs`, `delta_stream_binding.rs`, `device_scope_binding.rs`, `synchronization_binding.rs`, `synchronization_context.rs`, `synchronization_receipt.rs`, `synchronization_verification.rs`. Imports perform no work and confer no authority.

**File-specific invariant:** Expose exactly synchronization_context.rs, synchronization_binding.rs, device_scope_binding.rs, checkpoint_binding.rs, delta_stream_binding.rs, conflict_outcome_binding.rs, synchronization_receipt.rs, synchronization_verification.rs child descriptors; device scope, delta representation and application/receipt observations remain independent and do not establish posting. Direct owner-local child contracts: `checkpoint_binding.rs.md`, `conflict_outcome_binding.rs.md`, `delta_stream_binding.rs.md`, `device_scope_binding.rs.md`, `synchronization_binding.rs.md`, `synchronization_context.rs.md`, `synchronization_receipt.rs.md`, `synchronization_verification.rs.md`.

# Integration

```text
authorized peer, document and delivery projection
   ↓
synchronization module surface
   ↓
staged exchange and independently qualified application
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible synchronization module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransferIncomplete`, `DestinationUnapproved`, `RevokedAudience`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `upload_id`, `original_operation_id`, `checkpoint`, `projection_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A05](../../API-SERVER-ACCEPTANCE-175.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect synthetic synchronization catalogue with delta Received and owner application Unknown. Preserve all entries and separate statuses without transferring data or reconnecting.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a05`. This is design qualification only; execution and owner acceptance remain NotRun.
