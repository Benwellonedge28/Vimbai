<!-- Assign functional position reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Record dated relationship to verified location ID.

# Does not own

This file does not own Physical possession or owner reassignment.

# Invariants

Matching location label does not imply same position

# Integration

~~~text
Facilities owner and object's scoped identity
   ↓
Assign functional position reference
   ↓
Maintenance planning view
~~~

# Scalability

Maintain indexed effective history

# Determinism

Pin old revision with each work record

# Resource safety

No activation on unknown place identity

# Errors

Conflicting position blocks change

# Serialization

Scope, position ID, revision and effective date

# Testing

**Proposed; NotRun.** Same label at new position requires review
