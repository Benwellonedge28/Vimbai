<!-- Exact unit-aware legacy conversion; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify entitlement unit mapping.

# Does not own

This file does not own altering old route or inventing leave balances.

# Invariants

Equal 1.75 digits with incompatible or absent units do not reconcile.

# Integration

~~~text
Legacy sources and approved conversion revision
   ↓
Exact unit-aware legacy conversion
   ↓
Migration verifier
~~~

# Scalability

Page preserved typed reference pairs.

# Determinism

Pin exact unit/ratio and rounding rule if applicable.

# Resource safety

Unknown unit blocks cutover and keeps old route.

# Errors

UnitMissing and QuantityMismatch.

# Serialization

Preserve both exact original values with typed unit state.

# Testing

**Proposed; NotRun.** Equal numeric values with different units fail equivalence.
