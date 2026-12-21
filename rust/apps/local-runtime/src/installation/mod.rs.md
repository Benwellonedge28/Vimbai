# Ownership

This file owns the installation module surface contract for Local Runtime `installation`. The planned target `src/installation/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 675.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:675](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L675).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Node start, ready dependencies and current writer authority are separate. First run cannot silently initialize over an existing Book or assume a full runtime profile. Expose the mapped local interfaces: `discovery.rs`, `initialise.rs`, `installation_manifest.rs`, `installation_state.rs`, `ownership.rs`, `permissions.rs`, `repair.rs`, `uninstall_preparation.rs`, `validation.rs`, `version.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Expose exactly discovery, initialise, installation_manifest, installation_state, ownership, permissions, repair, uninstall_preparation, validation and version child descriptors; catalogue import cannot initialize, repair or remove a Book. Direct owner-local child contracts: `discovery.rs.md`, `initialise.rs.md`, `installation_manifest.rs.md`, `installation_state.rs.md`, `ownership.rs.md`, `permissions.rs.md`, `repair.rs.md`, `uninstall_preparation.rs.md`, `validation.rs.md`, `version.rs.md`.

# Integration

```text
approved profile configuration and local runtime context
   ↓
installation module surface
   ↓
scoped ready state and API composition
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible installation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnsupported`, `StoreUnavailable`, `AuthorityUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instance_id`, `profile_edition`, `activated_store_id`, `capability_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L01](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect ten synthetic descriptors with supplied stage Restored and owner-store readiness Unavailable; catalogue readback preserves ten entries and staged state without initializing or altering storage.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l01`. This is design qualification only; execution and owner acceptance remain NotRun.
