<!-- Separate suspended scope without data leakage; planned design only, no implementation claimed. -->

# Ownership

This file owns Suspended/refused authorization state.

# Does not own

This file does not own Credentials, network operations, payment execution, and authoritative journal mutation.

# Invariants

Metadata from formerly allowed feed not disclosed.

# Integration

~~~text
Qualified current policy and old account history
   ↓
Separate suspended scope without data leakage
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

**Proposed; NotRun.** A feed scope formerly authorized is revoked before a staged import resumes. Reject data retrieval and disclosure without revealing account details from the stale scope.
