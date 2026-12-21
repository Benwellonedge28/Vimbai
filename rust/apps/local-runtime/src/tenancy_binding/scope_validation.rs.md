<!-- Scope Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the scope validation contract for Local Runtime `tenancy_binding`. The pinned owner design declares `src/tenancy_binding/scope_validation.rs` at line 1075.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Local or loopback access does not grant protected Book authority. Resolve current policy and disclose only scoped minimum; only registered approved network endpoints are available. For scope validation, respect current verified Book scope and approved owner interface; avoid stale or broader disclosure. Data presence or a local process does not grant access.

# Integration

~~~text
current identity and scoped authority decisions
   ↓
Scope Validation
   ↓
loopback application routes and eligible readers
~~~

# Scalability

No semantic limit is imposed on eligible scope validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `IdentityUnverified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `instance_scope`, `book_id`, `authority_edition`, `decision_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A previously authorized offline user is revoked before reconnecting. The local copy does not grant protected writes or disclosure beyond current policy. For the scope validation boundary, assert the named invariant without changing owner state; record missing coverage separately.
