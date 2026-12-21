<!-- Track used and remaining receipt distinctly; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped unused amount under current revision.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Lost reply must not make consumed capacity available again.

# Integration

~~~text
Original qualified receipt and admitted slices
   ↓
Track used and remaining receipt distinctly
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

**Proposed; NotRun.** Apply a receipt, then lose reply. Recover by original operation and compare exact durable effect; duplicate retry cannot reduce balance again.
