<!-- Independent physical availability proof; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify departmental resource availability only from owner.

# Does not own

This file does not own changing inventory or fleet availability.

# Invariants

Ten requested, seven dispatched, six accepted means one transit is unavailable to exclusive reassignment.

# Integration

~~~text
Inventory custody evidence and authorized Book
   ↓
Independent physical availability proof
   ↓
Resource planning input
~~~

# Scalability

Page original custody tuples by stable keys.

# Determinism

Pin admitted state and owner checkpoint.

# Resource safety

Pending three not dispatched don't equal available reservation.

# Errors

AvailabilityUnknown, CustodyInTransit.

# Serialization

Store each exact role and receipt.

# Testing

**Proposed; NotRun.** Verify no exclusive availability inferred from one in transit.
