<!-- Track original restriction details; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact scoped source map.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

Equal row counts cannot excuse changed terms.

# Integration

~~~text
Restriction edition and authorised original bytes
   ↓
Track original restriction details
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
