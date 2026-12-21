# Ownership

This file owns the book binding module surface contract for Local Runtime `book_binding`. The planned target `src/book_binding/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1087.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1087](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1087).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Local or loopback access does not grant protected Book authority. Resolve current policy and disclose only scoped minimum; only registered approved network endpoints are available. Expose the mapped local interfaces: `book_activation.rs`, `book_availability.rs`, `book_closing.rs`, `book_export.rs`, `book_import.rs`, `book_opening.rs`, `book_recovery.rs`, `book_service.rs`, `container_binding.rs`, `local_book_discovery.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Expose exactly book_service, local_book_discovery, book_opening, book_closing, book_activation, book_availability, book_import, book_export, book_recovery and container_binding descriptor interfaces; the local catalogue cannot create Book authority. Direct owner-local child contracts: `book_activation.rs.md`, `book_availability.rs.md`, `book_closing.rs.md`, `book_export.rs.md`, `book_import.rs.md`, `book_opening.rs.md`, `book_recovery.rs.md`, `book_service.rs.md`, `container_binding.rs.md`, `local_book_discovery.rs.md`.

# Integration

```text
current identity and scoped authority decisions
   ↓
book binding module surface
   ↓
loopback application routes and eligible readers
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible book binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Inspect ten synthetic descriptors with supplied local availability Observed and owner-supplied access observation Unknown; retain ten entries and both statuses without opening, activating or importing a Book.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l02`. This is design qualification only; execution and owner acceptance remain NotRun.
