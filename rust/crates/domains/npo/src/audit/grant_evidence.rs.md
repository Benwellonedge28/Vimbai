<!-- Preserve grant restrictions on migration; planned design only, no implementation claimed. -->

# Ownership

This file owns Read-only audit signature of source scope.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

Changed restriction with identical count fails cutover.

# Integration

~~~text
Original grant ID and linked restrictions
   ↓
Preserve grant restrictions on migration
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

**Proposed; NotRun.** **NotRun.** Equal archive and source counts with one changed restriction fails cutover. A restored device with revoked grant cannot resume exports.
