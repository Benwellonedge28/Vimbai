# Ownership

This file owns the tenancy binding module surface contract for Local Runtime `tenancy_binding`. The planned target `src/tenancy_binding/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1070.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1070](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1070).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Local or loopback access does not grant protected Book authority. Resolve current policy and disclose only scoped minimum; only registered approved network endpoints are available. Expose the mapped local interfaces: `book_scope.rs`, `context.rs`, `isolation_verification.rs`, `membership_binding.rs`, `organisation_scope.rs`, `scope_validation.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Expose exactly context, organisation_scope, book_scope, membership_binding, scope_validation and isolation_verification descriptors; catalogue presence is not authority, qualification or isolation evidence. Direct owner-local child contracts: `book_scope.rs.md`, `context.rs.md`, `isolation_verification.rs.md`, `membership_binding.rs.md`, `organisation_scope.rs.md`, `scope_validation.rs.md`.

# Integration

```text
current identity and scoped authority decisions
   ↓
tenancy binding module surface
   ↓
loopback application routes and eligible readers
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible tenancy binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `IdentityUnverified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `instance_scope`, `book_id`, `authority_edition`, `decision_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L02](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect six synthetic descriptors where membership evidence Unknown and isolation verification NotRun remain separate. Preserve six entries and both statuses without obtaining real user information or changing membership.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l02`. This is design qualification only; execution and owner acceptance remain NotRun.
