<!-- Carry approved category lookup separately from object identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry approved category lookup separately from object identity.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Same category label across different catalogue not same object

# Integration

~~~text
Versioned classification refs
   ↓
Carry approved category lookup separately from object identity
   ↓
Catalogue display
~~~

# Scalability

Index scoped classification provider evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay classification provider without generating duplicate effects

# Resource safety

Validate current access before reading classification provider data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible classification provider proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact classification provider evidence status

# Testing

**Proposed; NotRun.** Two catalogues sharing label remain separately scoped
