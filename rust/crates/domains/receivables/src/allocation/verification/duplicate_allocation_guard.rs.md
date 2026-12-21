<!-- Reject semantic mismatch under reused ID; planned design only, no implementation claimed. -->

# Ownership

This file owns Original outcome or conflict.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Equal amounts not equivalence if target changed.

# Integration

~~~text
Original committed ID and changed target/digest
   ↓
Reject semantic mismatch under reused ID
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
