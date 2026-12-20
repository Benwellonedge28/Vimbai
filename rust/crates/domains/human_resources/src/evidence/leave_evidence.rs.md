<!-- Independent consumption evidence discipline; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify actual applied leave record by Original ID.

# Does not own

This file does not own redoing entitlement decrement.

# Invariants

Pending request 0.75 has no balance effect; qualified apply produces balance1.75 once.

# Integration

~~~text
Original approved leave movement receipt and opening balance proof
   ↓
Independent consumption evidence discipline
   ↓
Entitlement audit
~~~

# Scalability

Resolve original scoped movement keys.

# Determinism

Pin exact native units and rate basis if applicable.

# Resource safety

No infer consumption from scheduling.

# Errors

ConsumptionUnverified.

# Serialization

Store request, decision and receipt independently.

# Testing

**Proposed; NotRun.** Repeat same received proof leaves 1.75.
