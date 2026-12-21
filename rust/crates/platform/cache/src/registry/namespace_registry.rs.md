<!-- Registry / namespace registry; planned design only, no implementation claimed. -->

# Ownership

This file owns the namespace registry contract for Cache `registry`. The planned target `src/registry/namespace_registry.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 495.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected or external action runs here.

# Invariants

A cache is a derived copy, never authoritative evidence. Cache miss, expired, unavailable, negative result and valid null remain distinct; backend substitution cannot change this contract. For namespace registry, link the registry record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. A derived cache record never replaces source authority. Unknown, stale and absent are not verified zero.

# Integration

~~~text
owning source response and approved cache policy
   ↓
Registry / namespace registry
   ↓
scoped acceleration consumer
~~~

# Scalability

No semantic limit is imposed on eligible namespace registry work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BackendUnavailable`, `PolicyUnknown`, `EntryUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `namespace_id`, `policy_edition`, `source_revision`, `value_kind`, `backend_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for namespace registry, link the registry record to its original source edition, scope and cutoff. Keep count and display label identical while replacing one owning ID or edition; issuer or scope mismatch must not silently coalesce or resolve.
