<!-- Local-Runtime key recovery binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the key recovery binding contract for Local Runtime `security_binding/keys`. The planned target `src/security_binding/keys/key_recovery_binding.rs` appears in the pinned master at source line 1046.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Local or loopback access does not grant protected Book authority. Resolve current policy and disclose only scoped minimum; only registered approved network endpoints are available. For key recovery binding, preserve scoped original identity and verified checkpoints. Resolve uncertain writes via independent durable owner outcomes; recovered data does not confer current write authority.

# Integration

~~~text
current identity and scoped authority decisions
   ↓
Local-Runtime key recovery binding
   ↓
loopback application routes and eligible readers
~~~

# Scalability

No semantic limit is imposed on eligible key recovery binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeDenied`, `IdentityUnverified`, `AuthorityStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `instance_scope`, `book_id`, `authority_edition`, `decision_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A previously authorized offline user is revoked before reconnecting. The local copy does not grant protected writes or disclosure beyond current policy. Separately verify this key recovery binding read model reports unavailable rather than making an unqualified owner result appear complete.
