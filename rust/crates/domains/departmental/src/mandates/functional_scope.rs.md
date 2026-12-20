<!-- Functional scope separate from hierarchy; planned design only, no implementation claimed. -->

# Ownership

This file owns represent typed oversight without changing containment.

# Does not own

This file does not own granting cross-department access.

# Invariants

Oversight links can be allowed independently; structurally cyclical containment rejected.

# Integration

~~~text
Qualified oversight and independently owned hierarchy
   ↓
Functional scope separate from hierarchy
   ↓
Org visibility view
~~~

# Scalability

Page scopes by edge kind and purpose.

# Determinism

Pin graph editions separately.

# Resource safety

No fanout permissions from oversight.

# Errors

UnsupportedStructuralCycle.

# Serialization

Store edge kind and exact qualification refs.

# Testing

**Proposed; NotRun.** Add valid oversight without new operational edge or permission.
