<!-- Database historical snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns historical snapshot within the Database adapter’s temporal boundary. Its planned source is named in the owning master at 2187ba166dcc, not implemented at that pin.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle; no access decisions, network action or Ledger posting.

# Invariants

Capture verified stable scope and paired cuts; incompatible cuts produce explicit partiality.

# Integration

~~~text
Original domain timeline and store evidence
   ↓
Database historical snapshot
   ↓
Historical query and reporting consumer
~~~

# Scalability

No semantic limit is imposed on qualified temporal records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for effective interval, recorded and committed instants, original revision, authorized cut. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** DB92-06: Given Record a correction on February 5 effective January 1. Expected: January 31 recorded-cut view retains prior value; February 5 cut can show correction at its effective date. Check the historical snapshot contract at its declared snapshot; mismatched scope or edition does not qualify a result or mutate records.
