<!-- Change Record; planned design only, no implementation claimed. -->

# Ownership

This file owns change record within the Database adapter’s replication_binding boundary. Its planned source is named in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/replication_binding/change_record.rs` at line 2445.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Persist committed change reference and schema without inserting unqualified business outcome.

# Integration

~~~text
Authorized committed change feed
   ↓
Change Record
   ↓
Fenced receiver and scoped cursor
~~~

# Scalability

No semantic limit is imposed on qualified replication_binding records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for source, scope, immutable change, epoch, position and evidence grade. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** Given Transfer resumes against a different generation while one issued operation awaits receipt. Expected: Reject cursor and retain pending original ID; do not skip coverage or claim applied. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
