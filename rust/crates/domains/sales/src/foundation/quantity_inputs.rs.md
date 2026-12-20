<!-- Quantity input; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualify ordered quantities against declared units.

# Does not own

This file does not own Inventory movement or unit definitions.

# Invariants

Never add unlike units or derive accepted quantity from delivery

# Integration

~~~text
Common units and scoped owner observation
   ↓
Quantity input
   ↓
Fulfilment projection
~~~

# Scalability

Stream per order line not entire shipment history

# Determinism

Replay same quantity reference once

# Resource safety

Bound parsing by configured resources not business maximum

# Errors

Unit mismatch and over-allocation separate

# Serialization

Exact quantity, unit and source ID

# Testing

**Proposed; NotRun.** Ten ordered with six accepted gives four not inferred from dispatch
