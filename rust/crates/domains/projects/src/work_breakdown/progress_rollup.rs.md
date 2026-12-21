<!-- Leaf-only estimate rollup; planned design only, no implementation claimed. -->

# Ownership

This file owns aggregate covered child estimates without double count.

# Does not own

This file does not own approving baseline or converting unsupported units.

# Invariants

Children three and five hours sum eight; parent estimate not added and days without policy incomparable.

# Integration

~~~text
Scoped work tree and versioned estimate units
   ↓
Leaf-only estimate rollup
   ↓
Plan projection
~~~

# Scalability

Traverse scoped tree under resumable budget.

# Determinism

Stable descendant order and unit basis.

# Resource safety

Detect graph gaps and incompatible periods.

# Errors

IncomparableUnits, CoverageGap.

# Serialization

Persist contributing leaf IDs and exact output.

# Testing

**Proposed; NotRun.** Assert 8 hours and reject mixed unsupported denominator.
