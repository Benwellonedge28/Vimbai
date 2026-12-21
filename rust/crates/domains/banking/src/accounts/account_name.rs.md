<!-- Treat names as revisioned display data; planned design only, no implementation claimed. -->

# Ownership

This file owns Same account, distinct displayed alias revision.

# Does not own

This file does not own Credentials, network operations, payment execution, and authoritative journal mutation.

# Invariants

Rename cannot alter original linkage.

# Integration

~~~text
Authorized alias change and stable identity
   ↓
Treat names as revisioned display data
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

**Proposed; NotRun.** Two Books contain the same masked display account and provider name. Neither mapping can resolve through the other Book; account rename preserves prior linkage.
