<!-- Project vendor-authorized purchasing records only; planned design only, no implementation claimed. -->

# Ownership

This file owns Project vendor-authorized purchasing records only.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Paging cutoff does not allow protected fields after revoke

# Integration

~~~text
Current grants and frozen Catalogue cut
   ↓
Project vendor-authorized purchasing records only
   ↓
Purchasing discovery
~~~

# Scalability

Index scoped purchasing catalogue evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay purchasing catalogue without generating duplicate effects

# Resource safety

Validate current access before reading purchasing catalogue data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible purchasing catalogue proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact purchasing catalogue evidence status

# Testing

**Proposed; NotRun.** Second requested page after revoke not delivered
