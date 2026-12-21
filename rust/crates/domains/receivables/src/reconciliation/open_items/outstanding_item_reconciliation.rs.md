<!-- Reproduce actual outstanding remainder; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact remaining at cut.

# Does not own

This file does not own Provider or cash movement, automated notifications, journal mutation or owner escalation.

# Invariants

A linked USD5 reversal raises amount due once.

# Integration

~~~text
Open balance, qualified applied/reversed amounts
   ↓
Reproduce actual outstanding remainder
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
