<!-- Cache sensitivity binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the sensitivity binding contract for Cache `values/protection`. The planned target `src/values/protection/sensitivity_binding.rs` appears in the pinned master at source line 649.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. For sensitivity binding, link the values / protection record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

~~~text
source data and current scope decision
   ↓
Cache sensitivity binding
   ↓
authorized cache population and reply
~~~

# Scalability

No semantic limit is imposed on eligible sensitivity binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `AuthorityStale`, `EncodingUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_id`, `normalized_key`, `projection_id`, `authority_revision`, `source_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Same logical key in two Books yields two independent results. Revocation before lookup invalidates access even if cached entry remains fresh, without exposing titles or entry existence. Separately verify this sensitivity binding read model reports unavailable rather than making an unqualified owner result appear complete.
