<!-- Distinguish organizational rights from system permissions; planned design only, no implementation claimed. -->

# Ownership

This file owns Two independent representations.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

Management rights cannot establish an application grant.

# Integration

~~~text
Approved management clause and separate grant source
   ↓
Distinguish organizational rights from system permissions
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

**Proposed; NotRun.** **NotRun.** A partner holds 30 percent economic interest but has no current Book grant. The interest remains reportable by an authorized viewer and the partner receives no access.
