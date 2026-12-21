<!-- Verify full eligible amount exactly; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified full-credit candidate or review.

# Does not own

This file does not own Executing external fund movement, overriding source authority or certifying durable journal effects.

# Invariants

Never consume previously applied notes or unverified originals.

# Integration

~~~text
Original issue and remaining unused credit capacity
   ↓
Verify full eligible amount exactly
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
