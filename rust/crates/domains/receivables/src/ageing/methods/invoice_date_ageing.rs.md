<!-- Label permitted invoice-date basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact invoice-date-based age.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Do not silently treat as due-date projection.

# Integration

~~~text
Issued date and applicable historical policy
   ↓
Label permitted invoice-date basis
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
