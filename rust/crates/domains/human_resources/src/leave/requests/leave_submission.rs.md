<!-- Submitted leave doesn't use capacity; planned design only, no implementation claimed. -->

# Ownership

This file owns record submission for exact approved review.

# Does not own

This file does not own posting consumption or payment.

# Invariants

Requested 0.75 of held2.50 reduces nothing until qualified apply; repeat proves one.

# Integration

~~~text
Scoped original requested native quantity and leave unit
   ↓
Submitted leave doesn't use capacity
   ↓
Leave review inbox
~~~

# Scalability

Index by original request key.

# Determinism

Keep submission and consumed receipt distinct.

# Resource safety

Missing quantity remains invalid not zero.

# Errors

QuantityMissing, DecisionPending.

# Serialization

Store original amount/unit and separate approval evidence refs.

# Testing

**Proposed; NotRun.** Submit0.75 and no accepted movement keeps 2.50.
