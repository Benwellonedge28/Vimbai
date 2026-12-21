<!-- Database pagination request; planned design only, no implementation claimed. -->

# Ownership

This file owns pagination request within the Database adapter’s pagination boundary. Its planned source is named in the owning master at 2187ba166dcc, not implemented at that pin.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle; no access decisions, network action or Ledger posting.

# Invariants

Require explicit requested continuation scope and parse page size independently of access.

# Integration

~~~text
Pinned plan and last ordered key
   ↓
Database pagination request
   ↓
Page reader and continuation user
~~~

# Scalability

No semantic limit is imposed on qualified pagination records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for scope, plan digest, fixed cut, ordering keys, generation and continuation. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** DB92-03: Given Page through three equal-time records while a fourth commits, then change the cursor scope. Expected: Original pages cover exactly the three pinned records once; changed scope is rejected. Check the pagination request contract at its declared snapshot; mismatched scope or edition does not qualify a result or mutate records.
