<!-- Preserve original party identities; planned design only, no implementation claimed. -->

# Ownership

This file owns Frozen founding roster.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

Cannot replace an original partner by matching totals or display names.

# Integration

~~~text
Qualified formation roster and original partner IDs
   ↓
Preserve original party identities
   ↓
Authorized administrative and evidence views
~~~

# Scalability

Page scoped entities under fixed owner cuts.

# Determinism

Pin original IDs and rule/effective editions.

# Resource safety

No implicit state changes or disclosure from a read.

# Errors

ScopeDenied, EvidenceIncomplete.

# Serialization

Retain exact source refs and admissible status separately.

# Testing

**Proposed; NotRun.** **NotRun.** Fail after durable contribution application but before reply. A lookup by original operation returns the same result; changing linked partner during cutover blocks migration despite equal totals.
