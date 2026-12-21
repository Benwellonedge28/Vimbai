<!-- Match original fee without inferring posting; planned design only, no implementation claimed. -->

# Ownership

This file owns Matched fee and separate posting state.

# Does not own

This file does not own Provider or cash movement, automated notifications, journal mutation or owner escalation.

# Invariants

A verified fee or matched record is not a journal.

# Integration

~~~text
Verified fee and qualified Ledger witness if present
   ↓
Match original fee without inferring posting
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

**Proposed; NotRun.** A USD 5 bank fee is verified; candidate expense has no posted status until qualified receipt. Lose response after posting; lookup by original ID reconciles one receipt rather than a second posting.
