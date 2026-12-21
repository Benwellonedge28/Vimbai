<!-- Separate purchase quantities; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep ordered, received, accepted and held basis by line.

# Does not own

This file does not own Inspection authority or inventory movement.

# Invariants

Only accepted facts feed accepted quantity; do not add repeat receipts

# Integration

~~~text
Order, warehouse and qualified inspection facts
   ↓
Separate purchase quantities
   ↓
Matching projection
~~~

# Scalability

Per-line incremental projection at fixed cut

# Determinism

Deduplicate by scoped fact revision

# Resource safety

No silent unit conversion

# Errors

Unknown quality leaves quantity held or unresolved

# Serialization

Exact decimal quantity, unit and fact ID

# Testing

**Proposed; NotRun.** 12 ordered,10 received,9 accepted,1 held
