<!-- Sales contract: outstanding quantity; planned design only, no implementation claimed. -->

# Ownership

This file owns Project remaining authorized quantity.

# Does not own

This file does not own Warehouse stock.

# Invariants

Outstanding equals ordered less accepted less eligible cancellations at one cut

# Integration

~~~text
Order and acceptance facts
   ↓
Sales contract: outstanding quantity
   ↓
Fulfilment views
~~~

# Scalability

Incremental projection per line

# Determinism

Exact quantity in one unit and cut

# Resource safety

Reject cancellation that exceeds remaining

# Errors

Drift marks unresolved projection

# Serialization

Ordered, accepted, cancelled and cut

# Testing

**Proposed; NotRun.** Ten less six less three yields one outstanding
