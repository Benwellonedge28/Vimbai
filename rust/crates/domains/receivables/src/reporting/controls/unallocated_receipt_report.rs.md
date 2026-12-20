<!-- Show verified unapplied amount independently; planned design only, no implementation claimed. -->

# Ownership

This file owns USD30 unapplied and USD100 still open.

# Does not own

This file does not own Provider or cash movement, automated notifications, journal mutation or owner escalation.

# Invariants

No conflation with accounting posting.

# Integration

~~~text
USD30 verified receipt not yet allocated
   ↓
Show verified unapplied amount independently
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

**Proposed; NotRun.** USD 100 due and USD 30 verified but unapplied leaves USD 100 due. Qualified application makes USD 70 due and retry leaves it there. A USD 5 reversal points to original and raises amount due to USD 75 once.
