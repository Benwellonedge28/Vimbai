<!-- Detect exact account-identity mismatches; planned design only, no implementation claimed. -->

# Ownership

This file owns Named unresolved mismatch.

# Does not own

This file does not own Provider or cash movement, automated notifications, journal mutation or owner escalation.

# Invariants

Equal monetary totals cannot pass changed association.

# Integration

~~~text
Original and migrated scoped refs
   ↓
Detect exact account-identity mismatches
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

**Proposed; NotRun.** Two historical feeds total the same amount but map to different accounts. Cutover blocks on original identity mismatch, while legacy reads stay unchanged.
