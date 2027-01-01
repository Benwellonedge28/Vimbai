<!-- Journal Reader; planned design only, no implementation claimed. -->

# Ownership

This file owns journal reader within the Ledger Services’ journal_read boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/journal_read/journal_reader.rs` at line 322.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Retrieve only Core-validated journal representations from qualified committed source and distinguish pending documents.

# Integration

~~~text
Scoped journal selector and durable owner proof
   ↓
Journal Reader
   ↓
Authorized journal views
~~~

# Scalability

No semantic limit is imposed on qualified journal_read records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for Book, journal and line IDs, permission scope, verified cut and disclosure grade. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** Given A complete journal request receives a valid header but one required line is absent. Expected: Return incomplete without a full-authority total. Do not disclose restricted missing line details. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.

## As built, 2027-01-01

Built in `journal_reader.rs`. Tested by `a_draft_is_kept_apart_from_the_journal`. The ledger kernel's own types are reused rather than made again.
