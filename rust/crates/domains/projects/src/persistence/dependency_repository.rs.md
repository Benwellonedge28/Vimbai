<!-- Stable dependency edge storage; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve scoped edge identities and endpoints.

# Does not own

This file does not own activating imported graph.

# Invariants

Counts can agree while endpoint incorrect; migration blocks when authoritative crosswalk mismatches.

# Integration

~~~text
Source edge IDs and scoped migration map
   ↓
Stable dependency edge storage
   ↓
Dependency verification
~~~

# Scalability

Stream edge tuples by original key.

# Determinism

Pin exact source/target crosswalk edition.

# Resource safety

Never join same-display projects.

# Errors

EdgeMappingMismatch.

# Serialization

Carry original endpoints and translated IDs separately.

# Testing

**Proposed; NotRun.** Replace target at same counts; cutover refused.
