<!-- Record immutable exact reference independent of aliases; planned design only, no implementation claimed. -->

# Ownership

This file owns Record immutable exact reference independent of aliases.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Same alias elsewhere never binds historical quote

# Integration

~~~text
Catalogue identity registry
   ↓
Record immutable exact reference independent of aliases
   ↓
Reference resolution
~~~

# Scalability

Index scoped canonical reference evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay canonical reference without generating duplicate effects

# Resource safety

Validate current access before reading canonical reference data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible canonical reference proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact canonical reference evidence status

# Testing

**Proposed; NotRun.** Rename retains original while foreign alias not resolved
