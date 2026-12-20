<!-- Catalogue contract: catalogue relationship; planned design only, no implementation claimed. -->

# Ownership

This file owns Link distinct catalogues with scoped purpose.

# Does not own

This file does not own Offering ID or copied prices.

# Invariants

Related catalogues cannot alias exact offering identities

# Integration

~~~text
Qualified catalogue owner evidence
   ↓
Catalogue contract: catalogue relationship
   ↓
Scope-aware views
~~~

# Scalability

Page relation graph by stable key

# Determinism

Preserve relationship revision

# Resource safety

Reject cross-Book links absent proof

# Errors

Ambiguous relationship remains unresolved

# Serialization

Typed source, target and relation version

# Testing

**Proposed; NotRun.** Identical labels in related books remain different entries
