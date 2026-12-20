<!-- Detect duplicate without rewriting originals; planned design only, no implementation claimed. -->

# Ownership

This file owns Duplicate verdict or conflict.

# Does not own

This file does not own Credentials, network operations, payment execution, and authoritative journal mutation.

# Invariants

Same face amount alone does not qualify duplicate.

# Integration

~~~text
Two attempts and exact immutable semantic keys
   ↓
Detect duplicate without rewriting originals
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

**Proposed; NotRun.** Apply a receipt, then lose reply. Recover by original operation and compare exact durable effect; duplicate retry cannot reduce balance again.
