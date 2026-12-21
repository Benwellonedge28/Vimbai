# Ownership

This file owns the first run module surface contract for Local Runtime `first_run`. The planned target `src/first_run/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 963.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:963](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L963).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Node start, ready dependencies and current writer authority are separate. First run cannot silently initialize over an existing Book or assume a full runtime profile. Expose the mapped local interfaces: `book_setup_binding.rs`, `completion.rs`, `import_existing_binding.rs`, `installation_check.rs`, `owner_setup_binding.rs`, `recovery_option.rs`, `security_initialisation.rs`, `state.rs`, `storage_initialisation.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Expose exactly state, installation_check, security_initialisation, owner_setup_binding, storage_initialisation, book_setup_binding, import_existing_binding, recovery_option and completion descriptors; inspection cannot invoke first run or replace a restored Book. Direct owner-local child contracts: `book_setup_binding.rs.md`, `completion.rs.md`, `import_existing_binding.rs.md`, `installation_check.rs.md`, `owner_setup_binding.rs.md`, `recovery_option.rs.md`, `security_initialisation.rs.md`, `state.rs.md`, `storage_initialisation.rs.md`.

# Integration

```text
approved profile configuration and local runtime context
   ↓
first run module surface
   ↓
scoped ready state and API composition
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible first run module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Inspect nine synthetic descriptors with restoration recorded Staged and owner store Unavailable; retain nine entries and no completed state inference, without initiating setup.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l01`. This is design qualification only; execution and owner acceptance remain NotRun.
