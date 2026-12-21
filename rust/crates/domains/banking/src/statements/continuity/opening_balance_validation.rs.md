<!-- Tie prior close to current open; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified continuity or exception.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Same figures from distinct accounts cannot join.

# Integration

~~~text
Two dated exact scoped account observations
   ↓
Tie prior close to current open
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

**Proposed; NotRun.** Two historical feeds total the same amount but map to different accounts. Cutover blocks on original identity mismatch, while legacy reads stay unchanged.
