<!-- Separate deposit position and withdrawal availability; planned design only, no implementation claimed. -->

# Ownership

This file owns Native account category proof.

# Does not own

This file does not own Credentials, network operations, payment execution, and authoritative journal mutation.

# Invariants

Observed deposit not confirmed unrestricted cash.

# Integration

~~~text
Qualified deposit references and restriction evidence
   ↓
Separate deposit position and withdrawal availability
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

**Proposed; NotRun.** An account carries placeholder USD 0, observed USD 100 and a USD 20 restriction. Report each separately; do not assert spendable USD 80 without qualified bank availability and the defined basis.
