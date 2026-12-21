<!-- Resolve consumed leave after interruption; planned design only, no implementation claimed. -->

# Ownership

This file owns read original approval and usage receipt separately.

# Does not own

This file does not own debiting leave again.

# Invariants

Repeat delivery of already approved movement leaves 1.75 not 1.0.

# Integration

~~~text
Original request and actual owner consumption proof
   ↓
Resolve consumed leave after interruption
   ↓
Leave recovery view
~~~

# Scalability

Resolve by scope+original ID.

# Determinism

Separate approval and accepted movement identities.

# Resource safety

Don't apply on transport ACK alone.

# Errors

ConsumptionUnknown.

# Serialization

Retain original quantity and distinct proof roles.

# Testing

**Proposed; NotRun.** Stop after apply and re-fetch original balance 1.75.
