<!-- Backend Lifecycle; planned design only, no implementation claimed. -->

# Ownership

This file owns backend lifecycle within the Database adapter’s backends boundary. Its planned source is named in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/backends/backend_lifecycle.rs` at line 478.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Close and release local handles without erasing unknown operation outcome or permitting stale reuse.

# Integration

~~~text
Explicit backend configuration
   ↓
Backend Lifecycle
   ↓
Qualified adapter selector and service runtime
~~~

# Scalability

No semantic limit is imposed on qualified backends records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for adapter identity, profile revision, effective guarantees and qualification evidence. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** Given Hosted backend presents an unqualified profile or connection fails. Expected: Protected work is refused; no implicit adapter substitution or unsupported durability claim. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
