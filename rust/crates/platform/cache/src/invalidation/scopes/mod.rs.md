<!-- Src Invalidation Scopes module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named scopes module interfaces, including `book_invalidation.rs`, `dependency_invalidation.rs`, `installation_invalidation.rs`, `key_invalidation.rs`, `namespace_invalidation.rs`, `tag_invalidation.rs`, `tenant_invalidation.rs`. The pinned owner design declares `src/invalidation/scopes/mod.rs` at line 1116.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Pending refresh does not make old values current. Publish cache refill only against the active generation and supplied clock; authorization and source revisions cannot be silently refreshed from cache. Expose the mapped local interfaces: `book_invalidation.rs`, `dependency_invalidation.rs`, `installation_invalidation.rs`, `key_invalidation.rs`, `namespace_invalidation.rs`, `tag_invalidation.rs`, `tenant_invalidation.rs`. Importing the module performs no cache population, authoritative write or reference activation. Expose each previously verified child interface only in its declared role: `book_invalidation.rs`, `dependency_invalidation.rs`, `installation_invalidation.rs`, `key_invalidation.rs`, `namespace_invalidation.rs`, `tag_invalidation.rs`, `tenant_invalidation.rs`. Importing the group dispatches no work.

# Integration

~~~text
authoritative version transition and versioned freshness policy
   ↓
Src Invalidation Scopes module boundary
   ↓
generation-aware reader and refresher
~~~

# Scalability

No semantic limit is imposed on eligible invalidation / scopes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `GenerationMismatch`, `ClockUnqualified`, `SourceStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `generation`, `invalidated_at`, `freshness`, `clock_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Invalidate generation 7 during refill. A delayed generation-7 payload cannot repopulate generation 8 even if its TTL has not elapsed. In a synthetic composition fixture, import each previously qualified child (`book_invalidation.rs`, `dependency_invalidation.rs`, `installation_invalidation.rs`, `key_invalidation.rs`, `namespace_invalidation.rs`, `tag_invalidation.rs`, `tenant_invalidation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
