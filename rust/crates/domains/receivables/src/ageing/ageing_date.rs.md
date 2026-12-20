<!-- Keep effective report date separate from receipt time; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified day or unsupported date.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Never use clock fallback if effective source date unknown.

# Integration

~~~text
Approved calendar and as-of request
   ↓
Keep effective report date separate from receipt time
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

**Proposed; NotRun.** A contract's amended rate is not retroactive unless explicitly authorized; old events retain their original basis. Missing verified FX cannot be replaced by rate 1.
