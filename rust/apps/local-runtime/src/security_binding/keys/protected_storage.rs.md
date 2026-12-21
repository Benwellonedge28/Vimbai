# Ownership

This file owns the protected storage contract for Local Runtime `security_binding/keys`. The planned target `src/security_binding/keys/protected_storage.rs` appears in the [pinned master](../../../LOCAL-RUNTIME-DESIGN.md) at source line 1043.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1043](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1043).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Local or loopback access does not grant protected Book authority. Resolve current policy and disclose only scoped minimum; only registered approved network endpoints are available. For protected storage, carry security binding / keys data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

**File-specific invariant:** Protected-storage capability/status is separately supplied and exact to instance; missing protection evidence blocks protected use without revealing secret contents.

# Integration

```text
current identity and scoped authority decisions
   ↓
protected storage
   ↓
loopback application routes and eligible readers
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible protected storage work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Toy provider status unavailable for protected storage; expected no qualified access and redacted diagnostic.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l02`. This is design qualification only; execution and owner acceptance remain NotRun.
