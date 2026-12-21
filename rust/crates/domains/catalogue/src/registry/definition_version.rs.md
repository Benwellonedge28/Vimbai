<!-- Catalogue contract: definition version; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep immutable definition editions.

# Does not own

This file does not own Accepted quote repricing.

# Invariants

New definition versions do not rewrite earlier price terms

# Integration

~~~text
Definition change and published edition
   ↓
Catalogue contract: definition version
   ↓
Catalogue readers
~~~

# Scalability

Seek exact edition with identity key

# Determinism

Deterministic historical edition selection

# Resource safety

No implicit fallback to latest

# Errors

Missing historic edition unresolved

# Serialization

Edition ID and predecessor

# Testing

**Proposed; NotRun.** Price at R1 USD10 remains documented after R2 USD12
