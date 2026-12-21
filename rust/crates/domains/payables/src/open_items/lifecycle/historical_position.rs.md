<!-- Preserve frozen covered payable history; planned design only, no implementation claimed. -->

# Ownership

This file owns Covered historical item state.

# Does not own

This file does not own Executing external fund movement, overriding source authority or certifying durable journal effects.

# Invariants

Later facts and absent pages cannot edit old result.

# Integration

~~~text
Original population cut and eligible cursor
   ↓
Preserve frozen covered payable history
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

**Proposed; NotRun.** Read 501 eligible items at fixed cutoff; paginated totals reconcile to original snapshot. If the final page is unavailable, call the output incomplete rather than reporting fully verified totals.
