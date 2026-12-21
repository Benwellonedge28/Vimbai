# Ownership

This file owns the endpoint check contract for Local Runtime `diagnostics`. The planned target `src/diagnostics/endpoint_check.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1654.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1654](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1654).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Report exact readiness and false/unknown separately; power and resource pressure use configured budgets, not silent deletion. No live targets or external calls in fixtures. For endpoint check, carry diagnostics data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

**File-specific invariant:** Represent supplied endpoint diagnostic observation ID, edition and reported state separately from application readiness; absence of an observation is not successful connectivity.

# Integration

```text
scoped operational observations and synthetic fixtures
   ↓
endpoint check
   ↓
runtime status and safe verification
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible endpoint check work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `dependency_ref`, `status_kind`, `budget_edition`, `observed_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L06](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Given synthetic diagnostic rows E1 reported Unavailable and E2 Unknown, preserve both statuses and readiness NotRun without connecting to or probing an endpoint.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l06`. This is design qualification only; execution and owner acceptance remain NotRun.
