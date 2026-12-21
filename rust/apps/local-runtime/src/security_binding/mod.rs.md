# Ownership

This file owns the security binding module surface contract for Local Runtime `security_binding`. The planned target `src/security_binding/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1032.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1032](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1032).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Local or loopback access does not grant protected Book authority. Resolve current policy and disclose only scoped minimum; only registered approved network endpoints are available. Expose the mapped local interfaces: `context_binding.rs`, `enforcement_binding.rs`, `incidents/`, `keys/`, `local_trust_boundary.rs`, `obligations_binding.rs`, `policy_binding.rs`, `protection/`, `security_configuration.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Security facade composes scoped provider/policy/obligations and protection observations without issuing authority or operating credentials. Direct owner-local child contracts: `context_binding.rs.md`, `enforcement_binding.rs.md`, `incidents/mod.rs.md`, `keys/mod.rs.md`, `local_trust_boundary.rs.md`, `obligations_binding.rs.md`, `policy_binding.rs.md`, `protection/mod.rs.md`, `security_configuration.rs.md`.

# Integration

```text
current identity and scoped authority decisions
   ↓
security binding module surface
   ↓
loopback application routes and eligible readers
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible security binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Toy security context has current policy reference but missing obligations fulfillment; return unqualified and no protected state change.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l02`. This is design qualification only; execution and owner acceptance remain NotRun.
