<!-- Reconcile original and linked correction; planned design only, no implementation claimed. -->

# Ownership

This file owns Independent before/after projection.

# Does not own

This file does not own Executing external fund movement, overriding source authority or certifying durable journal effects.

# Invariants

Unapproved draft has no movement or net effect.

# Integration

~~~text
Original frozen view and approved note receipts
   ↓
Reconcile original and linked correction
   ↓
Authorized scoped accounting and operations consumers
~~~

# Scalability

Page scoped documents, owner outcomes and receipt refs.

# Determinism

Pin original identity, source revision and effective cut.

# Resource safety

Protect original availability and history; no effect from stale or incomplete facts.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry exact native Money where relevant and versioned scope/evidence references.

# Testing

**Proposed; NotRun.** Issue a USD 10 authorized credit note against original USD 100. Preserve original bytes and the correction separately; an unapproved draft notes no movement.
