<!-- Present reason-qualified restriction; planned design only, no implementation claimed. -->

# Ownership

This file owns Separate restriction evidence.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Cannot assume unrestricted remainder without availability proof.

# Integration

~~~text
Restriction owner/version and amount
   ↓
Present reason-qualified restriction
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

**Proposed; NotRun.** An account carries placeholder USD 0, observed USD 100 and a USD 20 restriction. Report each separately; do not assert spendable USD 80 without qualified bank availability and the defined basis.
