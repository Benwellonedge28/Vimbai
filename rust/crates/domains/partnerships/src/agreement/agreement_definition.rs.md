<!-- Separate agreement data from access; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed agreement evidence.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

Economic interest establishes no Book grant.

# Integration

~~~text
Exact organizational binding and approved definition
   ↓
Separate agreement data from access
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
