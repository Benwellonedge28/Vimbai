<!-- Availability provider; planned design only, no implementation claimed. -->

# Ownership

This file owns Read evidence contract for Inventory-qualified result.

# Does not own

This file does not own Stock authority, reservation or dispatch.

# Invariants

Cached quantity becomes stale advisory rather than current sellable

# Integration

~~~text
Inventory read owner
   ↓
Availability provider
   ↓
Listing and order preview
~~~

# Scalability

Bound multiget to scoped authorized requests

# Determinism

Pin source cut and observation freshness policy

# Resource safety

Drop unrelated stock dimensions

# Errors

Unavailable or stale distinct from zero

# Serialization

Qualified quantity, unit, cut and certainty

# Testing

**Proposed; NotRun.** Active listing and stale cached ten gives unknown sellable
