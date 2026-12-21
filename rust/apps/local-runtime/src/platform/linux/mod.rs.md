# Ownership

This file owns the platform / linux module surface contract for Local Runtime `platform/linux`. The planned target `src/platform/linux/mod.rs` appears in the [pinned master](../../../LOCAL-RUNTIME-DESIGN.md) at source line 1675.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1675](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1675).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Node start, ready dependencies and current writer authority are separate. First run cannot silently initialize over an existing Book or assume a full runtime profile. Expose the mapped local interfaces: `directories.rs`, `lifecycle.rs`, `permissions.rs`, `removable_storage.rs`, `service_binding.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Expose exactly directories, lifecycle, service_binding, permissions and removable_storage descriptor interfaces; catalogue import cannot access Linux resources. Direct owner-local child contracts: `directories.rs.md`, `lifecycle.rs.md`, `permissions.rs.md`, `removable_storage.rs.md`, `service_binding.rs.md`.

# Integration

```text
approved profile configuration and local runtime context
   ↓
platform / linux module surface
   ↓
scoped ready state and API composition
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible platform / linux module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnsupported`, `StoreUnavailable`, `AuthorityUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instance_id`, `profile_edition`, `activated_store_id`, `capability_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L01](../../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect five synthetic entries with supplied removable storage availability Unknown and installation stage Staged; retain distinct observations without mounting, connecting or accessing resources.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l01`. This is design qualification only; execution and owner acceptance remain NotRun.
