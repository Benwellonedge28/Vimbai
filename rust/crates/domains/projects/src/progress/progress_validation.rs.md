<!-- Progress proof identity verification; planned design only, no implementation claimed. -->

# Ownership

This file owns validate exact input IDs rather than aggregate equivalence.

# Does not own

This file does not own accepting work.

# Invariants

Different scoped ID with equal count and sum invalidates migration; 9 observed and 7 accepted remain distinct.

# Integration

~~~text
Original and candidate evidence snapshots
   ↓
Progress proof identity verification
   ↓
Progress cutover gate
~~~

# Scalability

Check coverage by canonical sorted refs.

# Determinism

Bind identity, unit and owner revision.

# Resource safety

No fallback from matching totals.

# Errors

EvidenceIdentityMismatch.

# Serialization

Persist permitted mismatch category and original source IDs.

# Testing

**Proposed; NotRun.** Replace one ref at equal totals and deny qualification.
