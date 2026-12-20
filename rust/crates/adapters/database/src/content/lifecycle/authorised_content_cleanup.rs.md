<!-- Database authorised content cleanup; planned design only, no implementation claimed. -->

# Ownership

This file owns authorised content cleanup within the Database adapter’s content boundary. Its planned source is named in the owning master at 2187ba166dcc, not implemented at that pin.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle; no access decisions, network action or Ledger posting.

# Invariants

Require current scope, no active holds or references and durable cleanup receipt; report partial failure honestly.

# Integration

~~~text
Authorized metadata and incoming bytes
   ↓
Database authorised content cleanup
   ↓
Staged content store and qualified reference
~~~

# Scalability

No semantic limit is imposed on qualified content records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for content ID, scope, version, length, chunk offsets, integrity grade and retention evidence. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** DB92-08: Given Content metadata survives but the final byte chunk is missing. Expected: Keep content pending or unavailable, never a committed object or synthesized zero-length result. Check the authorised content cleanup contract at its declared snapshot; mismatched scope or edition does not qualify a result or mutate records.
