<!-- Api-Server application context binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the application context binding contract for Api Server `context`. The planned target `src/context/application_context_binding.rs` appears in the pinned master at source line 828.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Resolve identity, scoped authority, approval and entitlement separately. Denied or stale authority cannot grant access or expose data; only owner-supported decisions enter qualified operations. For application context binding, validate the applicable context interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

# Integration

~~~text
verified caller context and owning policy decisions
   ↓
Api-Server application context binding
   ↓
scoped handler admission and protected projections
~~~

# Scalability

No semantic limit is imposed on eligible application context binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `ApprovalPending`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `approval_ref`, `policy_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An authenticated user with an active commercial plan no longer has the Book role. Deny the protected request and disclose no private resource metadata. Separately verify this application context binding read model reports unavailable rather than making an unqualified owner result appear complete.
