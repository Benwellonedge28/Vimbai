<!-- Sales revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Stable sales revision relation.

# Does not own

This file does not own Quote pricing or publication ownership.

# Invariants

New revision cannot modify earlier accepted terms

# Integration

~~~text
Sales write authority
   ↓
Sales revision
   ↓
Quote acceptance
~~~

# Scalability

Paginate revision history by stable key

# Determinism

Original accepted edition stays pinned

# Resource safety

Do not overwrite stale revisions

# Errors

Stale conditional write remains distinct from expiry

# Serialization

Aggregate scope and revision plus predecessor

# Testing

**Proposed; NotRun.** Accept valid USD40 V1 after USD45 V2 publication
