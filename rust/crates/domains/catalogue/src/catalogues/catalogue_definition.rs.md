<!-- Define stable Catalogue identity and versioned metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns Define stable Catalogue identity and versioned metadata.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Name changes don't rebind old offer references

# Integration

~~~text
Owner Catalogue definitions
   ↓
Define stable Catalogue identity and versioned metadata
   ↓
Catalogue views
~~~

# Scalability

Index scoped catalogue definition evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay catalogue definition without generating duplicate effects

# Resource safety

Validate current access before reading catalogue definition data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible catalogue definition proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact catalogue definition evidence status

# Testing

**Proposed; NotRun.** Rename same Catalog ID, unrelated same-name remains distinct
