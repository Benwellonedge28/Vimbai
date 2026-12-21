<!-- Bound custom metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns typed optional operational attributes under a category.

# Does not own

This file does not own authoritative identity or credentials.

# Invariants

Unknown fields are opaque, never override asset scope/type

# Integration

~~~text
Register metadata intake
   ↓
Bound custom metadata
   ↓
Authorized inventory of assets
~~~

# Scalability

Limit per-request attribute bytes, page results

# Determinism

Canonical keys and schema version

# Resource safety

Reject confidential key material in free-text collection policy

# Errors

AttributeSchemaMismatch without record overwrite

# Serialization

Attribute schema revision and typed scalar values

# Testing

**Proposed; NotRun.** Entering the owned asset serial as custom metadata never merges lease.
