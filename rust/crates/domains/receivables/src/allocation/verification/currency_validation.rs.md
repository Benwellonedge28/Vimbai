<!-- Qualify currency compatibility explicitly; planned design only, no implementation claimed. -->

# Ownership

This file owns Compatible or mismatch.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

No fallback rate or by-number cross-currency application.

# Integration

~~~text
Native source/target and authorized FX if applicable
   ↓
Qualify currency compatibility explicitly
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
