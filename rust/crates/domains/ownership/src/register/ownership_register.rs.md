<!-- Validate holder mappings during migration; planned design only, no implementation claimed. -->

# Ownership

This file owns canonical scoped ownership register projection.

# Does not own

This file does not own source cleanup or activation approval.

# Invariants

Migration must match stable issuer, holder, class, edition, quantities and lineage

# Integration

~~~text
Pinned source register
   ↓
Validate holder mappings during migration
   ↓
Authorized migration review
~~~

# Scalability

Stream comparisons with exact-key checkpoint

# Determinism

Canonical stable IDs independent of receipt order

# Resource safety

Block migration on one wrong issuer despite equal totals

# Errors

MigrationIdentityMismatch

# Serialization

Source row and target RegisterKey with immutable cut

# Testing

**Proposed; NotRun.** Swapped issuer for one class with same quantities blocks activation.
