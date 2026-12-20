<!-- Values / deserialization binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the deserialization binding contract for Cache `values/encoding`. The planned target `src/values/encoding/deserialization_binding.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 640.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected action is initiated by this companion.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. For deserialization binding, link the values / encoding record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. Cache values are derived. Stale, inaccessible, missing and verified zero are different outcomes; only the authorized owner can qualify an authoritative result.

# Integration

~~~text
source data and current scope decision
   ↓
Values / deserialization binding
   ↓
authorized cache population and reply
~~~

# Scalability

No semantic limit is imposed on eligible deserialization binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `AuthorityStale`, `EncodingUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_id`, `normalized_key`, `projection_id`, `authority_revision`, `source_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For deserialization binding, link the values / encoding record to its original source edition, scope and cutoff. The latter must retain prior qualified state and cannot grant authority.
