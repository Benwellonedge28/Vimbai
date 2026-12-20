<!-- Allocation receipt migration scope; planned design only, no implementation claimed. -->

# Ownership

This file owns verify original to target departmental identity mapping.

# Does not own

This file does not own activating writer or changing allocation economics.

# Invariants

Same-name units, matching USD totals and counts cannot qualify incorrect stable identity or receipt destination.

# Integration

~~~text
Explicit crosswalk edition and original Costing receipt
   ↓
Allocation receipt migration scope
   ↓
Migration verifier
~~~

# Scalability

Page identities and receipt pairs.

# Determinism

Bind target mapping to stable Book/source identity.

# Resource safety

Block activation on mismapped record without modifying source.

# Errors

MappingConflict and UnmappedDepartment.

# Serialization

Keep original/new IDs and qualification separately.

# Testing

**Proposed; NotRun.** Swap departments with same amount; activation blocked.
