<!-- Functional oversight is not containment or grant; planned design only, no implementation claimed. -->

# Ownership

This file owns typed dated functional reporting edges.

# Does not own

This file does not own assigning manager permissions or changing financial history.

# Invariants

Functional, operational and financial relationships remain distinct. Only structural containment is judged by containment cycle policy, and an edge may not become another type implicitly. Preserve approved prior reports against their old cut.

# Integration

~~~text
Approved functional relation and structural snapshot
   ↓
Functional oversight is not containment or grant
   ↓
Department reporting
~~~

# Scalability

Traverse per relation type on completeness-qualified cut.

# Determinism

Pin kind, revision and interval.

# Resource safety

No permission inherited from graph reachability.

# Errors

StructuralCycle, RelationTypeMismatch, AuthorityUnverified.

# Serialization

Department/Book IDs, relation type and effective edition.

# Testing

**Proposed; NotRun.** Functional oversight may coexist, but proposed containment cycle stays blocked and no approval right follows.
