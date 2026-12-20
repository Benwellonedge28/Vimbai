<!-- Keep supplier claim versus qualified payable separate; planned design only, no implementation claimed. -->

# Ownership

This file owns Read evidence with mismatched identity flagged.

# Does not own

This file does not own Executing external fund movement, overriding source authority or certifying durable journal effects.

# Invariants

Identical totals do not qualify wrong creditors.

# Integration

~~~text
Supplier original statement and scoped owner records
   ↓
Keep supplier claim versus qualified payable separate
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

**Proposed; NotRun.** Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked.
