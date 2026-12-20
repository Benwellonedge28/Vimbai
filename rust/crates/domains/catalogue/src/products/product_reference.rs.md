<!-- Catalogue contract: product reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve exact product references.

# Does not own

This file does not own Alias or term reassignment.

# Invariants

References must distinguish edition-sensitive use from stable identity

# Integration

~~~text
Definition registry and explicit scope
   ↓
Catalogue contract: product reference
   ↓
Sales and Catalogue consumers
~~~

# Scalability

Index scoped IDs

# Determinism

Pin source effective edition where required

# Resource safety

Fail before dereferencing foreign ID

# Errors

Unknown edition not current fallback

# Serialization

Scope, stable ID, optional edition

# Testing

**Proposed; NotRun.** Same alias from different catalogue never qualified
