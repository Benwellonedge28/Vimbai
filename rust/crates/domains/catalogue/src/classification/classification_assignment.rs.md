<!-- Preserve versioned classification assignment edges; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve versioned classification assignment edges.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Changing classification fields cannot rebind historical quote

# Integration

~~~text
Approved category assignment and product ref
   ↓
Preserve versioned classification assignment edges
   ↓
Catalogue history
~~~

# Scalability

Index scoped classification assignment evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay classification assignment without generating duplicate effects

# Resource safety

Validate current access before reading classification assignment data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible classification assignment proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact classification assignment evidence status

# Testing

**Proposed; NotRun.** Earlier quote stays original after reclassification
