<!-- Last accessible reservation race; planned design only, no implementation claimed. -->

# Ownership

This file owns serialize record allocation for exact facility slot.

# Does not own

This file does not own dispatching vehicle or assessing disability.

# Invariants

In 08–09 one accessible slot admits at most one contender; 09–10 is outside the window.

# Integration

~~~text
Qualified capacity cut and original claims
   ↓
Last accessible reservation race
   ↓
Reservation owner
~~~

# Scalability

Lock independent partition/window scopes only.

# Determinism

Use half-open intervals and expected owner revision.

# Resource safety

Uncertain result cannot free committed slot.

# Errors

CapacityConflict and OutcomeUnknown.

# Serialization

Persist original claim and one durable receipt.

# Testing

**Proposed; NotRun.** Race last slot and verify adjacent window is separate.
