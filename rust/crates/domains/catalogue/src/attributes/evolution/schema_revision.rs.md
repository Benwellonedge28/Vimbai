<!-- Catalogue contract: schema revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Record schema evolution lineage.

# Does not own

This file does not own Activate unvalidated new catalogues.

# Invariants

Prior edition remains available until complete verified migration

# Integration

~~~text
Approved schema successor and scoped manifest
   ↓
Catalogue contract: schema revision
   ↓
Migration controller
~~~

# Scalability

Stream validated diff

# Determinism

Cutover binds exact verified manifest

# Resource safety

Fail closed under missing source proof

# Errors

Migration blocked by identity mismatch

# Serialization

Old and new schema IDs, verification receipt

# Testing

**Proposed; NotRun.** Two equal-size batches with swapped links cannot activate
