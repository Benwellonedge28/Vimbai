<!-- Verify acyclic operational edges separately; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify operational hierarchy and accepted matrix references.

# Does not own

This file does not own applying graph or granting actor permissions.

# Invariants

Structural cycle refused; cross-functional link may qualify separately if approved.

# Integration

~~~text
Typed edge candidates and current qualified graph
   ↓
Verify acyclic operational edges separately
   ↓
Org review gate
~~~

# Scalability

Run bounded cycle/coverage check by type.

# Determinism

Pin graph edition; deterministic offending edge ordering.

# Resource safety

No membership promotion from oversight.

# Errors

CycleDetected, EdgeScopeUnverified.

# Serialization

Store candidate kind and proof refs.

# Testing

**Proposed; NotRun.** A cyclic containment proposal refused despite valid functional relation.
