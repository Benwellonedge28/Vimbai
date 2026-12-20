<!-- Scope agreement identifiers; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified reference or collision.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

Matching titles and totals do not resolve swapped partners.

# Integration

~~~text
Book, entity and stable agreement ID
   ↓
Scope agreement identifiers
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
