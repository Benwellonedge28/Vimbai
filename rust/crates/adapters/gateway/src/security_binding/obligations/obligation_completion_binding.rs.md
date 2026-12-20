<!-- Gateway obligation completion binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the obligation completion binding contract for Gateway `security_binding/obligations`. The planned target `src/security_binding/obligations/obligation_completion_binding.rs` appears in the pinned master at source line 1199.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Authentication, visibility, commercial entitlement and current authorization are separate checks. Public access is explicit and narrowly declared. Use established security interfaces and owner decisions only. For obligation completion binding, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied.

# Integration

~~~text
independent authentication, access decisions and scoped policy
   ↓
Gateway obligation completion binding
   ↓
authorized request admission
~~~

# Scalability

No semantic limit is imposed on eligible obligation completion binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthenticationRequired`, `ScopeDenied`, `ApprovalPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `decision_ref`, `access_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An authenticated paid user no longer belongs to the requested Book. Refuse the protected request and reveal no protected metadata. Separately verify this obligation completion binding read model reports unavailable rather than making an unqualified owner result appear complete.
