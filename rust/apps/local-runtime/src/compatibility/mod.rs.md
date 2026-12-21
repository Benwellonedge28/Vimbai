# Ownership

This file owns the compatibility module surface contract for Local Runtime `compatibility`. The planned target `src/compatibility/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1731.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1731](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1731).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Power loss, restore and offline sync preserve provisional work without activating it. Verify actual contents, links and current authority; only owner receipt can prove commitment. Expose the mapped local interfaces: `api_compatibility.rs`, `legacy_arguments.rs`, `legacy_directory_layout.rs`, `legacy_environment.rs`, `legacy_health_contract.rs`, `legacy_profiles.rs`, `legacy_signing_secret.rs`, `migration_report.rs`, `storage_compatibility.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Compatibility facade preserves original configuration and migration observations; unknown legacy editions remain explicit without activating writer or authority. Direct owner-local child contracts: `api_compatibility.rs.md`, `legacy_arguments.rs.md`, `legacy_directory_layout.rs.md`, `legacy_environment.rs.md`, `legacy_health_contract.rs.md`, `legacy_profiles.rs.md`, `legacy_signing_secret.rs.md`, `migration_report.rs.md`, `storage_compatibility.rs.md`.

# Integration

```text
verified archive, scoped command and durable owner references
   ↓
compatibility module surface
   ↓
isolated restore and separately approved writer activation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two fictional legacy editions have one missing mapping; keep its historical label and unresolved status without replacing it.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l03`. This is design qualification only; execution and owner acceptance remain NotRun.
