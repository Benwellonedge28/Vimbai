<!-- Show approved corrective-action lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns Linked action status.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

Proposal does not modify finding or repair missing original source.

# Integration

~~~text
Original finding and separately authorized successor
   ↓
Show approved corrective-action lineage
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
