<!-- Propose effect without capacity use; planned design only, no implementation claimed. -->

# Ownership

This file owns Read-only before/after candidate.

# Does not own

This file does not own Executing external fund movement, overriding source authority or certifying durable journal effects.

# Invariants

Preview cannot reduce outstanding.

# Integration

~~~text
Qualified target and verified unapplied source
   ↓
Propose effect without capacity use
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

**Proposed; NotRun.** USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid.
