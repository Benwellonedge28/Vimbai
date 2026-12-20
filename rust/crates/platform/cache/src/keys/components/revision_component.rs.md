<!-- Keys / revision component; planned design only, no implementation claimed. -->

# Ownership

This file owns the revision component contract for Cache `keys/components`. The planned target `src/keys/components/revision_component.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 577.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected or external action runs here.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. For revision component, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision. A derived cache record never replaces source authority. Unknown, stale and absent are not verified zero.

# Integration

~~~text
source data and current scope decision
   ↓
Keys / revision component
   ↓
authorized cache population and reply
~~~

# Scalability

No semantic limit is imposed on eligible revision component work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `AuthorityStale`, `EncodingUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_id`, `normalized_key`, `projection_id`, `authority_revision`, `source_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for revision component, carry edition or generation, the effective and observed cutoffs and the applicable policy. Keep count and display label identical while replacing one owning ID or edition; issuer or scope mismatch must not silently coalesce or resolve.
