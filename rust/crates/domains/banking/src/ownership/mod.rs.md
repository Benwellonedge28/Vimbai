# Ownership

This file owns editions of qualified mappings from original scoped account identities to Books.

# Does not own

This file does not own context decoding, beneficial title or authentication.

# Invariants

A change in display label creates a view revision, not a rebind of the underlying immutable linkage.

# Integration

~~~text
accepted owner linkage evidence
   ↓
linkage edition
   ↓
scoped account resolver
~~~

# Scalability

Page linkage history by Book and stable key; retaining history is not optional on a large Book.

# Determinism

Resolve by linkage identity and edition, not display label.

# Resource safety

Retain the previous immutable edition; use no cross-Book alias cache.

# Errors

LinkMissing and ScopeConflict remain distinct.

# Serialization

Version link_id, book_id, source_id and display_revision separately.

# Testing

Proposed; NotRun. Rename the visible account in Book A while Book B has the same old label. Both links remain stable and B’s edition does not change.

Provenance: pinned owner source, line 724; original design case `rust/crates/domains/banking/BANKING-ACCEPTANCE-157.md#A`.
