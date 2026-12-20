<!-- Separate admission from accounting effect; planned design only, no implementation claimed. -->

# Ownership

This file owns Pending/confirmed accounting linkage.

# Does not own

This file does not own Executing external fund movement, overriding source authority or certifying durable journal effects.

# Invariants

No journal effect inferred from successful lifecycle write.

# Integration

~~~text
Admitted correction and scoped independent owner proof
   ↓
Separate admission from accounting effect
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

**Proposed; NotRun.** Write payment record, interrupt before invoice update, and reconcile by original ID and actual durable records. Apply authorized effect once without duplicating evidence or pretending ledger was posted.
