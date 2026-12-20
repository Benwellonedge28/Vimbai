<!-- Book-scoped employee mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify stable employee identity translation.

# Does not own

This file does not own merging two workers by name.

# Invariants

Equal display names in different Books preserve independently scoped identities.

# Integration

~~~text
Approved exact crosswalk and current authorized scope
   ↓
Book-scoped employee mapping
   ↓
HR integration translation
~~~

# Scalability

Batch under scoped original IDs.

# Determinism

Freeze mapping revision and effective range.

# Resource safety

No alternate-scope existence leaks.

# Errors

IdentityMappingUnknown.

# Serialization

Retain old/new exact stable keys and Book scopes.

# Testing

**Proposed; NotRun.** Map same name twice for two Books without merging.
