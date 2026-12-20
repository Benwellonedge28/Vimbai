<!-- Catalogue contract: internal catalogue; planned design only, no implementation claimed. -->

# Ownership

This file owns Project scoped internal listing.

# Does not own

This file does not own Access Control grants.

# Invariants

Rows from no longer authorized partitions stay hidden

# Integration

~~~text
Catalogue snapshot and current grants
   ↓
Catalogue contract: internal catalogue
   ↓
Internal applications
~~~

# Scalability

Page large sets using cut-bound cursor

# Determinism

Stable authorized ordering

# Resource safety

Revalidate before exposing page metadata

# Errors

Distinguish denied from expired cut

# Serialization

Cursor scope, edition and visible columns

# Testing

**Proposed; NotRun.** Revocation between two pages stops disclosure
