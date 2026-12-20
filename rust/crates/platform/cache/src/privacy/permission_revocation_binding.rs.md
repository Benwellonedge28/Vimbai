<!-- Privacy / permission revocation binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the permission revocation binding contract for Cache `privacy`. The planned target `src/privacy/permission_revocation_binding.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 1835.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected action is initiated here.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. For permission revocation binding, require current scoped policy and audience references. Cached presence, package acquisition and successful validation do not grant disclosure or further use. An authorized authoritative lookup is independent of a cache result. Stale, absent, unknown and verified zero are distinct states.

# Integration

~~~text
source data and current scope decision
   ↓
Privacy / permission revocation binding
   ↓
authorized cache population and reply
~~~

# Scalability

No semantic limit is imposed on eligible permission revocation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `AuthorityStale`, `EncodingUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_id`, `normalized_key`, `projection_id`, `authority_revision`, `source_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For permission revocation binding, require current scoped policy and audience references. Replay in the same scope using one incompatible source edition and verify the original qualified result is retained.
