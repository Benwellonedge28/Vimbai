<!-- Admin operation registry; planned design only, no implementation claimed. -->

# Ownership

This file owns the operation registry contract for Admin `administrative_operations`. The planned target `src/administrative_operations/operation_registry.rs` appears in the pinned master at source line 1909.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Requests, review and applicable authority are separate. Admin does not own grants, identity or external command execution; audit records authenticated actor independently from requester labels. For operation registry, bind the administrative operations interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect.

# Integration

~~~text
verified actor and scoped administrative intent
   ↓
Admin operation registry
   ↓
authority owner and request review
~~~

# Scalability

No semantic limit is imposed on eligible operation registry work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalMissing`, `ActorUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `scope_ref`, `actor_ref`, `approval_revision`, `operation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An administrator for Book A selects Book B. Stage neither its policy change nor its privileged action, and emit only scoped denial evidence. Separately verify this operation registry read model reports unavailable rather than making an unqualified owner result appear complete.
