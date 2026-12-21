# Ownership

This file owns the synchronisation binding module surface contract for Local Runtime `synchronisation_binding`. The planned target `src/synchronisation_binding/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1251.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1251](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1251).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Power loss, restore and offline sync preserve provisional work without activating it. Verify actual contents, links and current authority; only owner receipt can prove commitment. Expose the mapped local interfaces: `activation.rs`, `background_execution_binding.rs`, `configuration.rs`, `conflict_status.rs`, `connectivity_trigger.rs`, `deactivation.rs`, `manual_exchange.rs`, `progress.rs`, `provider_binding.rs`, `recovery_binding.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Expose exactly configuration, provider_binding, activation, deactivation, connectivity_trigger, background_execution_binding, progress, conflict_status, manual_exchange and recovery_binding descriptors; catalogue presence does not enable sync or execute an exchange. Direct owner-local child contracts: `activation.rs.md`, `background_execution_binding.rs.md`, `configuration.rs.md`, `conflict_status.rs.md`, `connectivity_trigger.rs.md`, `deactivation.rs.md`, `manual_exchange.rs.md`, `progress.rs.md`, `provider_binding.rs.md`, `recovery_binding.rs.md`.

# Integration

```text
verified archive, scoped command and durable owner references
   ↓
synchronisation binding module surface
   ↓
isolated restore and separately approved writer activation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible synchronisation binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveUnverified`, `OperationUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_id`, `book_id`, `original_operation_id`, `writer_epoch`, `sync_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L03](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect ten synthetic descriptors with supplied connectivity observation Unknown and progress Pending; preserve ten entries and both statuses without activating synchronization or making a connection.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l03`. This is design qualification only; execution and owner acceptance remain NotRun.
