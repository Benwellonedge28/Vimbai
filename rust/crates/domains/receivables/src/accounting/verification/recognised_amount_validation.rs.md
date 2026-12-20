<!-- Confirm total against admitted issuance; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact qualified amount or gap.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Quote or duplicate evidence cannot add another USD100.

# Integration

~~~text
Issued invoice and qualified recognition evidence
   ↓
Confirm total against admitted issuance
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

**Proposed; NotRun.** An issued USD 100 invoice appears once when accepted by its owner; a retry cannot add another USD 100. A quote with equal number or name under another Book never joins it.
