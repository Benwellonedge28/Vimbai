<!-- Api-Server membership revocation binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the membership revocation binding contract for Api Server `tenancy/verification`. The planned target `src/tenancy/verification/membership_revocation_binding.rs` appears in the pinned master at source line 944.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Resolve identity, scoped authority, approval and entitlement separately. Denied or stale authority cannot grant access or expose data; only owner-supported decisions enter qualified operations. For membership revocation binding, use only current verified scoped evidence. Omit unauthorized content and metadata; a cached decision or response carries no fresh authority.

# Integration

~~~text
verified caller context and owning policy decisions
   ↓
Api-Server membership revocation binding
   ↓
scoped handler admission and protected projections
~~~

# Scalability

No semantic limit is imposed on eligible membership revocation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `ApprovalPending`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `approval_ref`, `policy_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An authenticated user with an active commercial plan no longer has the Book role. Deny the protected request and disclose no private resource metadata. Separately verify this membership revocation binding read model reports unavailable rather than making an unqualified owner result appear complete.
