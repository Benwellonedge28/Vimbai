<!-- Sales contract: dispatch reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Reference qualified dispatch facts.

# Does not own

This file does not own Delivery and acceptance reporting ownership.

# Invariants

No dispatch-only promotion of delivered amounts

# Integration

~~~text
Warehouse dispatch evidence
   ↓
Sales contract: dispatch reference
   ↓
Fulfilment read model
~~~

# Scalability

Page by scoped shipment ID

# Determinism

Immutable replay dedup by owner ID

# Resource safety

Don't merge equal-count shipments without IDs

# Errors

Unknown dispatch provenance is pending

# Serialization

Shipment line IDs and exact quantity

# Testing

**Proposed; NotRun.** Eight dispatches do not imply seven delivered
