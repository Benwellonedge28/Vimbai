<!-- Capture exact scoped price request with source dimensions; planned design only, no implementation claimed. -->

# Ownership

This file owns Capture exact scoped price request with source dimensions.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

No implicit substitution of latest price or missing tax treatment

# Integration

~~~text
Qualified quote and amount context
   ↓
Capture exact scoped price request with source dimensions
   ↓
Sales review
~~~

# Scalability

Index scoped price request evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay price request without generating duplicate effects

# Resource safety

Validate current access before reading price request data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible price request proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact price request evidence status

# Testing

**Proposed; NotRun.** Absent tax basis stays unresolved with exact 0.03
