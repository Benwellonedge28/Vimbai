# Ownership

This file owns the hosting / transports module surface contract for Local Runtime `hosting/transports`. The planned target `src/hosting/transports/mod.rs` appears in the [pinned master](../../../LOCAL-RUNTIME-DESIGN.md) at source line 885.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:885](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L885).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Local or loopback access does not grant protected Book authority. Resolve current policy and disclose only scoped minimum; only registered approved network endpoints are available. Expose the mapped local interfaces: `embedded.rs`, `local_network.rs`, `local_socket.rs`, `loopback.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Transport catalogue retains each transport's separate scope/readiness/status; one qualified transport does not qualify every interface. Direct owner-local child contracts: `embedded.rs.md`, `local_network.rs.md`, `local_socket.rs.md`, `loopback.rs.md`.

# Integration

```text
current identity and scoped authority decisions
   ↓
hosting / transports module surface
   ↓
loopback application routes and eligible readers
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible hosting / transports module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `IdentityUnverified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `instance_scope`, `book_id`, `authority_edition`, `decision_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L02](../../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy transport catalogue has embedded qualified observation and local-network unknown; preserve individual results without fallback.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l02`. This is design qualification only; execution and owner acceptance remain NotRun.
