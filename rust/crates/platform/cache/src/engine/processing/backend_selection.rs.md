# Ownership

This file owns the backend selection contract for Cache `engine/processing`. The planned target `src/engine/processing/backend_selection.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 462.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

A cache is a derived copy, never authoritative evidence. Cache miss, expired, unavailable, negative result and valid null remain distinct; backend substitution cannot change this contract. For backend selection, link the engine / processing record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

```text
owning source response and approved cache policy
   ↓
backend selection
   ↓
scoped acceleration consumer
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible backend selection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BackendUnavailable`, `PolicyUnknown`, `EntryUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `namespace_id`, `policy_edition`, `source_revision`, `value_kind`, `backend_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C01](../../../CACHE-ACCEPTANCE-170.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/cache/CACHE-DESIGN.md#L462). This file documents a planned module, not current runtime behavior. Extend [C01](../../../CACHE-ACCEPTANCE-170.md#c01) with an isolated synthetic fixture:

Select cache backend X for generation A, then disable X mid-request. The pinned operation either resolves through a configured owner path for cut A or reports unavailable; it must not switch to a stale unknown backend or return zero.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
