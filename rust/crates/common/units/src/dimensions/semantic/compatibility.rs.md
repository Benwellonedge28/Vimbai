<!-- Semantic unit-kind compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns checking that source/target units and measure kinds may be combined.

# Does not own

This file does not own converting unrelated units by dimensions alone.

# Invariants

A count and dimensionless ratio cannot add just because both share dimension vector.

# Integration

~~~text
Qualified typed units and intended operation
   ↓
Semantic unit-kind compatibility
   ↓
Arithmetic admission
~~~

# Scalability

Compare only requested typed operands.

# Determinism

Pin kind registry and applicability revision.

# Resource safety

Fail without coercing stored or imported quantities.

# Errors

IncompatibleKind and UnknownUnit stay distinct.

# Serialization

Store qualified kind pair and explicit basis.

# Testing

**Proposed; NotRun.** One count plus a ratio fails even with both units represented as dimensionless.
