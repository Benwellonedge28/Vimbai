<!-- Database bulk verification; planned design only, no implementation claimed. -->

# Ownership

This file owns bulk verification within the Database adapter’s bulk boundary. Its planned source is named in the owning master at 2187ba166dcc, not implemented at that pin.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle; no access decisions, network action or Ledger posting.

# Invariants

Inject crash between chunks and verify the resumed batch retains one effect per item and accurate partial counts.

# Integration

~~~text
Scoped import manifest and immutable item IDs
   ↓
Database bulk verification
   ↓
Chunk executor and reconciliation
~~~

# Scalability

No semantic limit is imposed on qualified bulk records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for batch ID, scoped item keys, expected coverage, chunk and receipt grades. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** DB92-07: Given Crash after first batch chunk commits before its response. Expected: Resolve first chunk by original IDs and continue without duplicate writes; other chunks are not inferred complete. Check the bulk verification contract at its declared snapshot; mismatched scope or edition does not qualify a result or mutate records.
