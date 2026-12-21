<!-- Exact asset scope; planned design only, no implementation claimed. -->

# Ownership

This file owns authorization scope binding for asset operations.

# Does not own

This file does not own membership grants or Book transfers.

# Invariants

Use ActOn scope established before any asset resolution

# Integration

~~~text
Book authorization owner
   ↓
Exact asset scope
   ↓
Asset module entrypoints
~~~

# Scalability

Scoped keys partition register scans

# Determinism

Recheck owning scope after deriving ID

# Resource safety

Do not reveal foreign record existence

# Errors

ResourceUnavailable for ungranted or absent scoped asset

# Serialization

TenantId, BookId, capability and AssetId

# Testing

**Proposed; NotRun.** Reusing one serial in another Book yields no disclosure.
