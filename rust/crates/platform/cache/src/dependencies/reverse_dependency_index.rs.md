<!-- Dependencies / reverse dependency index; planned design only, no implementation claimed. -->

# Ownership

This file owns the reverse dependency index contract for Cache `dependencies`. The planned target `src/dependencies/reverse_dependency_index.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 1201.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected or external action runs here.

# Invariants

Pending refresh does not make old values current. Publish cache refill only against the active generation and supplied clock; authorization and source revisions cannot be silently refreshed from cache. For reverse dependency index, link the dependencies record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. A derived cache record never replaces source authority. Unknown, stale and absent are not verified zero.

# Integration

~~~text
authoritative version transition and versioned freshness policy
   ↓
Dependencies / reverse dependency index
   ↓
generation-aware reader and refresher
~~~

# Scalability

No semantic limit is imposed on eligible reverse dependency index work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `GenerationMismatch`, `ClockUnqualified`, `SourceStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `generation`, `invalidated_at`, `freshness`, `clock_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for reverse dependency index, link the dependencies record to its original source edition, scope and cutoff. Remove one independently qualifying reference; verify a typed unavailable, incomplete, or unknown result instead of promoting readiness.
