<!-- Age amount remaining after admitted effects; planned design only, no implementation claimed. -->

# Ownership

This file owns Age USD70 only after owner acceptance.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Verified unapplied still leaves USD100 open.

# Integration

~~~text
Open invoice USD100 and separately applied USD30
   ↓
Age amount remaining after admitted effects
   ↓
Authorized administrative and owner evidence consumers
~~~

# Scalability

Page fixed authorized observations and independently verified owner receipts.

# Determinism

Pin original identity and native Money/date roles.

# Resource safety

Preserve historical evidence and withhold partial claims.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry original scoped references and explicit proof class.

# Testing

**Proposed; NotRun.** USD 100 due and USD 30 verified but unapplied leaves USD 100 due. Qualified application makes USD 70 due and retry leaves it there. A USD 5 reversal points to original and raises amount due to USD 75 once.
