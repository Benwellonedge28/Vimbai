<!-- Link consignment to qualified shipment evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns link consignment to qualified shipment evidence.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Shipment assignment is not confirmed carrier trip.

# Integration

~~~text
Qualified logistics evidence for shipment assignment
   ↓
Link consignment to qualified shipment evidence
   ↓
Scoped consignments reader
~~~

# Scalability

Read the scoped shipment assignment references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing shipment assignment and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing shipment assignment evidence.

# Errors

MissingShipmentAssignmentEvidence, ScopeMismatch.

# Serialization

Encode link consignment to qualified shipment evidence with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Write one accepted request without verified pickup.
