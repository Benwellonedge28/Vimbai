<!-- Read booked separately from settlement; planned design only, no implementation claimed. -->

# Ownership

This file owns Booked provider observation only.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Cleared must not be equated to settled, applied or posted.

# Integration

~~~text
Provider-booked original row
   ↓
Read booked separately from settlement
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

**Proposed; NotRun.** A bank feed labels USD 100 cleared, but the qualified settlement proof is absent. Count as observed, not settled, not applied and not posted.
