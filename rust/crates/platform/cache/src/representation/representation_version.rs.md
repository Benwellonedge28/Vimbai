<!-- Representation / representation version; planned design only, no implementation claimed. -->

# Ownership

This file owns the representation version contract for Cache `representation`. The planned target `src/representation/representation_version.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 1737.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. For representation version, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
source data and current scope decision
   ↓
Representation / representation version
   ↓
authorized cache population and reply
~~~

# Scalability

No semantic limit is imposed on eligible representation version work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `AuthorityStale`, `EncodingUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_id`, `normalized_key`, `projection_id`, `authority_revision`, `source_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/representation/representation_version.rs, use an isolated fixture for this contract: For representation version, carry edition or generation, the effective and observed cutoffs and the applicable policy. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
