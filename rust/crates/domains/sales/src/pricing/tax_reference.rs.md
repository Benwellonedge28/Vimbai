<!-- Retain scoped treatment citation without determining tax; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain scoped treatment citation without determining tax.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Unqualified basis cannot default to zero or changed accepted price

# Integration

~~~text
Qualified fiscal owner ref
   ↓
Retain scoped treatment citation without determining tax
   ↓
Sales quote validation
~~~

# Scalability

Index scoped tax reference evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay tax reference without generating duplicate effects

# Resource safety

Validate current access before reading tax reference data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible tax reference proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact tax reference evidence status

# Testing

**Proposed; NotRun.** Missing tax basis explicitly flagged
