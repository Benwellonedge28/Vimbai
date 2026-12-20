<!-- Database index cost estimation; planned design only, no implementation claimed. -->

# Ownership

This file owns index cost estimation within the Database adapter’s indexing boundary. Its planned source is named in the owning master at 2187ba166dcc, not implemented at that pin.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle; no access decisions, network action or Ledger posting.

# Invariants

Treat stale statistics as estimates, not rejection of valid semantics or false no-result.

# Integration

~~~text
Canonical records and immutable index plan
   ↓
Database index cost estimation
   ↓
Index verifier and query planner
~~~

# Scalability

No semantic limit is imposed on qualified indexing records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for index identity, equality semantics, exact coverage, schema and qualification state. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** DB92-05: Given Build an index with matching row count but incorrect stable IDs. Expected: Do not qualify the index or retire the prior valid generation; report mismatch. Check the index cost estimation contract at its declared snapshot; mismatched scope or edition does not qualify a result or mutate records.
