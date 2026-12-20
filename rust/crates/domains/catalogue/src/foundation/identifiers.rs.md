<!-- Maintain stable local product edition identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Maintain stable local product edition identity.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Rename and same-label cross-scope products do not rebind quotes

# Integration

~~~text
Qualified source ID and Book context
   ↓
Maintain stable local product edition identity
   ↓
Catalogue lookup
~~~

# Scalability

Index scoped identifiers evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay identifiers without generating duplicate effects

# Resource safety

Validate current access before reading identifiers data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible identifiers proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact identifiers evidence status

# Testing

**Proposed; NotRun.** Rename keeps historical accepted quote reference
