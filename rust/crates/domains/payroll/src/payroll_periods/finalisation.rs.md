<!-- Original period finalisation boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns person-independent run close review preserving original facts.

# Does not own

This file does not own reopening based on later time.

# Invariants

24 hours gross USD240 stays immutable; +2 later goes separately even if finalization reviewed.

# Integration

~~~text
Original approved run, current period state and close receipt
   ↓
Original period finalisation boundary
   ↓
Period audit
~~~

# Scalability

Page finalised run proofs under scoped period.

# Determinism

Pin actual closed cut and revision.

# Resource safety

Retain late facts outside original cut unless separate authority.

# Errors

PeriodFinalized, OutcomeUnknown.

# Serialization

Store cutoff, multiple runs and separate correction lineage.

# Testing

**Proposed; NotRun.** Close then submit late time, original unchanged.
