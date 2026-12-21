<!-- Database legacy numeric conversion; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy numeric conversion within the Database adapter’s encoding boundary. Its planned source is named in the owning master at 2187ba166dcc, not implemented at that pin.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle; no access decisions, network action or Ledger posting.

# Invariants

Keep old decode behavior isolated to a compatibility ingress, record its provenance and reject silent precision loss in protected paths.

# Integration

~~~text
Common exact typed value and schema
   ↓
Database legacy numeric conversion
   ↓
Backend codec and owner readback
~~~

# Scalability

No semantic limit is imposed on qualified encoding records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for type, schema, canonical value, unit/scale and source provenance. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** DB92-01: Given Write 123456789012345678901.550001 as an exact decimal, then compare missing, null, and zero. Expected: Qualified read returns the exact value in its currency and scale; absent, null and zero remain distinct. Check the legacy numeric conversion contract at its declared snapshot; mismatched scope or edition does not qualify a result or mutate records.
