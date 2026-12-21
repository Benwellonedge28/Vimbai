<!-- Inbox Receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns inbox receipt within the Database adapter’s event_binding boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin. The pinned owner design declares `src/event_binding/inbox/inbox_receipt.rs` at line 2592.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Distinguish received and applied, binding qualified evidence to the exact event and consumer.

# Integration

~~~text
Scoped source operation and verified change
   ↓
Inbox Receipt
   ↓
Outbox, consumer inbox and replay
~~~

# Scalability

No semantic limit is imposed on qualified event_binding records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for event, source occurrence, original operation, claim epoch and commit reference. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

**Proposed; NotRun.** Given Source commits and worker stops before publishing outbox intent externally. Expected: Recover original event exactly once logically under supported contract; consumer processing remains unproven. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
