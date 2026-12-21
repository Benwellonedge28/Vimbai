<!-- Namespaces / namespace invalidation; planned design only, no implementation claimed. -->

# Ownership

This file owns the namespace invalidation contract for Cache `namespaces`. The planned target `src/namespaces/namespace_invalidation.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 536.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. For namespace invalidation, preserve raw source reference and declared units or code namespace. Distinguish unknown, ambiguous, unsupported and confirmed unmapped instead of choosing a default. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
source data and current scope decision
   ↓
Namespaces / namespace invalidation
   ↓
authorized cache population and reply
~~~

# Scalability

No semantic limit is imposed on eligible namespace invalidation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `AuthorityStale`, `EncodingUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_id`, `normalized_key`, `projection_id`, `authority_revision`, `source_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/namespaces/namespace_invalidation.rs, use an isolated fixture for this contract: For namespace invalidation, preserve raw source reference and declared units or code namespace. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
