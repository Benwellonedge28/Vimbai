<!-- Contract execution revision race; planned design only, no implementation claimed. -->

# Ownership

This file owns compare-and-set of aggregate revision and effect identity.

# Does not own

This file does not own issuing independent duplicate outbox events.

# Invariants

Only one eligible command commits aggregate, original receipt and logical outbox occurrence atomically

# Integration

~~~text
Qualified execution command under expected rev
   ↓
Contract execution revision race
   ↓
Contract runtime and outbox
~~~

# Scalability

single aggregate conditional commit with bounded conflict resolution

# Determinism

pin expected revision and request digest

# Resource safety

failed write leaves no event/candidate promotion

# Errors

StaleRevision, ReplayConflict

# Serialization

expected/result rev and immutable outcome identity

# Testing

**Proposed; NotRun.** Concurrent commands race one edition; commit one and exact replay original receipt.
