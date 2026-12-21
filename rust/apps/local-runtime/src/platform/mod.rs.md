# Ownership

This file owns the platform module surface contract for Local Runtime `platform`. The planned target `src/platform/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1670.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1670](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1670).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Node start, ready dependencies and current writer authority are separate. First run cannot silently initialize over an existing Book or assume a full runtime profile. Expose the mapped local interfaces: `android/`, `contracts.rs`, `ios/`, `linux/`, `macos/`, `portable/`, `selection.rs`, `windows/`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Expose exactly contracts, selection, linux, windows, macos, android, ios and portable descriptors; a platform descriptor does not initialize OS resources or grant any capability. Direct owner-local child contracts: `android/mod.rs.md`, `contracts.rs.md`, `ios/mod.rs.md`, `linux/mod.rs.md`, `macos/mod.rs.md`, `portable/mod.rs.md`, `selection.rs.md`, `windows/mod.rs.md`.

# Integration

```text
approved profile configuration and local runtime context
   ↓
platform module surface
   ↓
scoped ready state and API composition
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible platform module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Inspect eight synthetic platform entries, with selection recorded Draft and platform service readiness Unknown. Catalogue readback retains eight descriptors and status separation without changing platforms.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l01`. This is design qualification only; execution and owner acceptance remain NotRun.
