<!-- Tenancy organisation validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the organisation validation contract for Tenancy `membership/validation`. The planned target `src/membership/validation/organisation_validation.rs` appears in the pinned master at source line 610.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Record invitation created, opened, accepted and active membership separately. For protected access to organisation-owned Books require active organisation authority; do not upgrade the ordinary legacy Book fallback into protected access. For organisation validation, bind the membership / validation record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
current organisation membership and approved Book scope change
   ↓
Tenancy organisation validation
   ↓
access decision consumers and Book registry
~~~

# Scalability

No semantic limit is imposed on eligible organisation validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MembershipInactive`, `ReviewRequired`, `OwnershipConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `organisation_id`, `subject_id`, `invitation_state`, `membership_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A revoked organisation member has a legacy active Book row. Preserve ordinary legacy behavior, but deny protected ledger access and ensure opening a link alone never activates a membership. Separately verify this organisation validation read model reports unavailable rather than making an unqualified owner result appear complete.
