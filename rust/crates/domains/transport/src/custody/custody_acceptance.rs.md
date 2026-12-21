<!-- Exact partial handoff acceptance; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify new custodian membership.

# Does not own

This file does not own physical handling procedure or posting.

# Invariants

Ten announced, eight collected, seven offered, six accepted, one rejected; two remain original custodian and two uncollected.

# Integration

~~~text
Original pickup and scoped destination acceptance
   ↓
Exact partial handoff acceptance
   ↓
Custody view
~~~

# Scalability

Page exact units by custody slot.

# Determinism

Bind disjoint admitted source IDs.

# Resource safety

Missing matching acceptance retains old custodian.

# Errors

EvidenceMissing and CustodyConflict.

# Serialization

Retain all five measures and current owners.

# Testing

**Proposed; NotRun.** Assert six accepted, two original custody and two uncollected.
