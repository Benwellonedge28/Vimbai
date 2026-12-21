# Ownership

This file owns the offline module surface contract for Integrations `offline`. The planned target `src/offline/mod.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1878.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:1878](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L1878).

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Resume missing ranges without replaying confirmed rows. Verify mapping and ordered durable checkpoint before activation; restored data is not write authority. Expose the mapped local interfaces: `cached_metadata_binding.rs`, `deferred_operation.rs`, `deferred_validation.rs`, `durable_queue_binding.rs`, `local_exchange/`, `offline_capabilities.rs`, `offline_integration_context.rs`, `reconnect/`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Inert owner-local facade exposes provisional source record, local exchange/deferred intents and supplied owner result/context descriptors. Import cannot execute or issue authority. Exact direct Rust child contracts: offline_integration_context.rs, offline_capabilities.rs, deferred_operation.rs, deferred_validation.rs, durable_queue_binding.rs, cached_metadata_binding.rs, local_exchange/mod.rs, reconnect/mod.rs. Direct owner-local child contracts: `cached_metadata_binding.rs.md`, `deferred_operation.rs.md`, `deferred_validation.rs.md`, `durable_queue_binding.rs.md`, `local_exchange/mod.rs.md`, `offline_capabilities.rs.md`, `offline_integration_context.rs.md`, `reconnect/mod.rs.md`.

# Integration

```text
scoped transfer cursor and durable checkpoint
   ↓
offline module surface
   ↓
same-scope resume and migration review
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible offline module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RangeMissing`, `CursorStale`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `checkpoint_revision`, `scope_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [I04](../../INTEGRATIONS-ACCEPTANCE-169.md#i04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy offline records share label but different source cut and receipt coverage. Reader no connection or application.

Original acceptance trace: `rust/crates/platform/integrations/INTEGRATIONS-ACCEPTANCE-169.md#i04`. This is design qualification only; execution and owner acceptance remain NotRun.
