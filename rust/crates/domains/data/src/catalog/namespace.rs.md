<!-- Scoped dataset identity; planned design only, no implementation claimed. -->

# Ownership

This file owns stable catalog namespace IDs and migration alias resolution.

# Does not own

This file does not own tenant lifecycle or mutations to source records.

# Invariants

Same names across scopes do not imply shared identity; ambiguous legacy aliases remain unresolved.

# Integration

~~~text
Scoped registration and crosswalk
   ↓
Scoped dataset identity
   ↓
Catalog lookup
~~~

# Scalability

Page scoped aliases.

# Determinism

Pin namespace and mapping edition.

# Resource safety

Do not disclose another scope’s names.

# Errors

AmbiguousAlias and ScopeMismatch differ.

# Serialization

Store stable scope, namespace, dataset and authorized aliases.

# Testing

**Proposed; NotRun.** Same label in two tenants cannot cross-resolve.
