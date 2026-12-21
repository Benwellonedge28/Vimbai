# Ownership

This file owns the quarantine binding contract for Local Runtime `security_binding/incidents`. The planned target `src/security_binding/incidents/quarantine_binding.rs` appears in the [pinned master](../../../LOCAL-RUNTIME-DESIGN.md) at source line 1057.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1057](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1057).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Local or loopback access does not grant protected Book authority. Resolve current policy and disclose only scoped minimum; only registered approved network endpoints are available. For quarantine binding, carry security binding / incidents data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

**File-specific invariant:** Quarantine observation retains supplied incident ID, scope and current status separately; a report is not an independently issued isolation action.

# Integration

```text
current identity and scoped authority decisions
   ↓
quarantine binding
   ↓
loopback application routes and eligible readers
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible quarantine binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Toy incident Q has historical review and no confirmed current quarantine result; report unresolved, no action.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l02`. This is design qualification only; execution and owner acceptance remain NotRun.
