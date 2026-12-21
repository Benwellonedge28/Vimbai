<!-- Retain independently distinct external rows; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped source evidence set.

# Does not own

This file does not own Provider or cash movement, automated notifications, journal mutation or owner escalation.

# Invariants

Same amount cannot disguise duplicate transport vs distinct source IDs.

# Integration

~~~text
Exact provider row IDs, content and sequence
   ↓
Retain independently distinct external rows
   ↓
Authorized administrative and historical review consumers
~~~

# Scalability

Page original facts under fixed Book, account or debtor cuts.

# Determinism

Freeze original identity, policy revision, date role and exact native units.

# Resource safety

Unknowns remain explicit; do not mutate or disclose from a projection.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry exact underlying references and independent proof class.

# Testing

**Proposed; NotRun.** Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation.
