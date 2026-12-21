<!-- Distinct containment and matrix records; planned design only, no implementation claimed. -->

# Ownership

This file owns represent scoped operational graph and functional relations with typed edges.

# Does not own

This file does not own issuing roles or treating functional tie as structural.

# Invariants

Operational graph must stay acyclic; qualified matrix relationship separate and conveys no access.

# Integration

~~~text
Department registry and typed edge scopes
   ↓
Distinct containment and matrix records
   ↓
Organisational view
~~~

# Scalability

Page scoped graph layers separately.

# Determinism

Pin hierarchy and matrix editions.

# Resource safety

Reject containment cycles before any change.

# Errors

StructuralCycleDetected.

# Serialization

Store typed relation identity and decision receipts.

# Testing

**Proposed; NotRun.** Add valid oversight, then refuse cyclic containment.
