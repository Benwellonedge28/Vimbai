<!-- Shipment reference discovery; planned design only, no implementation claimed. -->

# Ownership

This file owns shipment reference discovery at a named scoped evidence cut.

# Does not own

This file does not own physical execution, equipment control, money transfer, or external owner commitments.

# Invariants

Unconfirmed consignment assignment does not appear as verified trip.

# Integration

~~~text
Qualified logistics administrative evidence for shipments
   ↓
Shipment reference discovery
   ↓
Scoped read or subsequent owner qualification
~~~

# Scalability

Resolve only relevant indexed shipments records in restartable scoped pages.

# Determinism

Retain stable source IDs, original policy version, and exact cut when repeating shipment reference discovery.

# Resource safety

Keep unauthorized or incomplete rows outside published shipment reference discovery and never mutate source evidence on retry.

# Errors

IncompleteShipmentsEvidence, WrongScope.

# Serialization

Encode source owner, exact quantity or typed unknown, effective cut and revision without reconstructing authority.

# Testing

**Proposed; NotRun.** Synthetic: Unconfirmed consignment assignment does not appear as verified trip. Verify no physical or posting side effects.
