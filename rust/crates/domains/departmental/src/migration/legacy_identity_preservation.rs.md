<!-- Legacy identity without merging; planned design only, no implementation claimed. -->

# Ownership

This file owns verify stable Department IDs before migrations.

# Does not own

This file does not own creating organization identity or permissions.

# Invariants

Same names in one Book remain different; equal counts/amounts cannot allow an erroneous mapping.

# Integration

~~~text
Original IDs and approved crosswalk
   ↓
Legacy identity without merging
   ↓
Migration cutover
~~~

# Scalability

Stream immutable source-to-target pairs.

# Determinism

Pin edition and source receipt lineage.

# Resource safety

Require source retained and no target activation if wrong.

# Errors

AmbiguousCrosswalk, ScopeMappingMismatch.

# Serialization

Serialize original and proposed identities separately.

# Testing

**Proposed; NotRun.** Swap allocations of equal value; cutover denied.
