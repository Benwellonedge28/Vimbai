<!-- Representation / decompression budget; planned design only, no implementation claimed. -->

# Ownership

This file owns the decompression budget contract for Cache `representation`. The planned target `src/representation/decompression_budget.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 1743.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. For decompression budget, isolate scope and workload, and enforce configured resource policy. Surface incomplete outcomes; coalesce only matching authorized requests and do not change owner records. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
source data and current scope decision
   ↓
Representation / decompression budget
   ↓
authorized cache population and reply
~~~

# Scalability

No semantic limit is imposed on eligible decompression budget work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `AuthorityStale`, `EncodingUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_id`, `normalized_key`, `projection_id`, `authority_revision`, `source_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/representation/decompression_budget.rs, use an isolated fixture for this contract: For decompression budget, isolate scope and workload, and enforce configured resource policy. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
