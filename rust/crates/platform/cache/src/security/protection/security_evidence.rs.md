<!-- Security Evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the security evidence contract for Cache `security/protection`. The pinned owner design declares `src/security/protection/security_evidence.rs` at line 1792.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. For security evidence, require current scoped policy and audience references. Cached presence, package acquisition and successful validation do not grant disclosure or further use.

# Integration

~~~text
source data and current scope decision
   ↓
Security Evidence
   ↓
authorized cache population and reply
~~~

# Scalability

No semantic limit is imposed on eligible security evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `AuthorityStale`, `EncodingUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_id`, `normalized_key`, `projection_id`, `authority_revision`, `source_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Same logical key in two Books yields two independent results. Revocation before lookup invalidates access even if cached entry remains fresh, without exposing titles or entry existence. For the security evidence boundary, assert the named invariant without changing owner state; record missing coverage separately.
