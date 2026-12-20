<!-- Sales contract: customer acknowledgement; planned design only, no implementation claimed. -->

# Ownership

This file owns Record scoped acknowledgement.

# Does not own

This file does not own Physical delivery and acceptance.

# Invariants

Acknowledged quantity cannot replace accepted quantity

# Integration

~~~text
Buyer acknowledgement evidence
   ↓
Sales contract: customer acknowledgement
   ↓
Read model
~~~

# Scalability

Page per order

# Determinism

Replay stable event key

# Resource safety

Validate scope before association

# Errors

Unqualified source remains pending

# Serialization

Proof date and named order revision

# Testing

**Proposed; NotRun.** Buyer acknowledges dispatch but six separately accepted only
