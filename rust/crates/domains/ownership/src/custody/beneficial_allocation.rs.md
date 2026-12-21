<!-- Pooled position keeps unresolved beneficial remainder; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified attribution of specific units in pooled positions.

# Does not own

This file does not own moving custody, changing title or granting access.

# Invariants

Evidence binds identified interests and retains unassigned remainder without guessing. Sum cannot exceed pooled units. Keep claimant, legal owner and custodian distinct. Succession authority cannot distribute an unassigned unit by inference.

# Integration

~~~text
Qualified pooled record and beneficiary evidence
   ↓
Pooled position keeps unresolved beneficial remainder
   ↓
Ownership/audit views
~~~

# Scalability

Page scoped allocation frontier with exact remainder.

# Determinism

Pin custody, issue/class and prior revision.

# Resource safety

Opaque beneficiary IDs and restricted access.

# Errors

UnassignedInterest, PositionBasisMismatch, AllocationExceedsPosition.

# Serialization

Pool and beneficiary identities, assigned/unassigned units and cut.

# Testing

**Proposed; NotRun.** 60 pooled, 25 and 20 qualified yields 15 unassigned and no automatic redistribution.
