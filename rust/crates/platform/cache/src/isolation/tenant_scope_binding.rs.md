<!-- Isolation / tenant scope binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the tenant scope binding contract for Cache `isolation`. The planned target `src/isolation/tenant_scope_binding.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 1864.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. For tenant scope binding, require current scoped policy and audience references. Cached presence, package acquisition and successful validation do not grant disclosure or further use. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
source data and current scope decision
   ↓
Isolation / tenant scope binding
   ↓
authorized cache population and reply
~~~

# Scalability

No semantic limit is imposed on eligible tenant scope binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `AuthorityStale`, `EncodingUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_id`, `normalized_key`, `projection_id`, `authority_revision`, `source_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/isolation/tenant_scope_binding.rs, use an isolated fixture for this contract: For tenant scope binding, require current scoped policy and audience references. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
