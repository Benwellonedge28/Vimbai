<!-- Bind original Ledger proof only; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified link or pending lookup.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

No ledger effect from feed flag.

# Integration

~~~text
Ledger source and bank observation with scope
   ↓
Bind original Ledger proof only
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
