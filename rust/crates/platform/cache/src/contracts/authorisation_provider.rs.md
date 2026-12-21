# Ownership

This file owns the authorisation provider contract for Cache `contracts`. The planned target `src/contracts/authorisation_provider.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 419.

Exact owning design pin: [rust/crates/platform/cache/CACHE-DESIGN.md:419](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/cache/CACHE-DESIGN.md#L419).

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

A cache is a derived copy, never authoritative evidence. Cache miss, expired, unavailable, negative result and valid null remain distinct; backend substitution cannot change this contract. For authorisation provider, link the contracts record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

**File-specific invariant:** Cache authorization interface references exact independent owner decision for requested scope and operation. Missing/unknown result blocks cache read or mutation without returning values.

# Integration

```text
owning source response and approved cache policy
   ↓
authorisation provider
   ↓
scoped acceleration consumer
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible authorisation provider work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BackendUnavailable`, `PolicyUnknown`, `EntryUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `namespace_id`, `policy_edition`, `source_revision`, `value_kind`, `backend_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C01](../../CACHE-ACCEPTANCE-170.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy cache lookup under scope B has decision for A only. Refuse/withhold and no cache record altered.

Original acceptance trace: `rust/crates/platform/cache/CACHE-ACCEPTANCE-170.md#c01`. This is design qualification only; execution and owner acceptance remain NotRun.
