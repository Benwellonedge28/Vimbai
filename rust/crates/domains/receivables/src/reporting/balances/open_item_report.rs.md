<!-- Use authorized admitted items only; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped item list or gap.

# Does not own

This file does not own Credentials, network operations, payment execution, and authoritative journal mutation.

# Invariants

Draft and duplicate receipt do not create new USD100.

# Integration

~~~text
Qualified invoice revisions and admission proof
   ↓
Use authorized admitted items only
   ↓
Authorized administrative and historical evidence consumers
~~~

# Scalability

Page scoped facts and receipts under a fixed complete cut.

# Determinism

Pin original stable ID, exact native roles and effective revision.

# Resource safety

No mutation or disclosure from missing or stale proof.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact scoped original evidence with separate qualification status.

# Testing

**Proposed; NotRun.** An issued USD 100 invoice appears once when accepted by its owner; a retry cannot add another USD 100. A quote with equal number or name under another Book never joins it.
