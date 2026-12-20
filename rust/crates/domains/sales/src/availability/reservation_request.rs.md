<!-- Describe scoped reservation intent and expected owner revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Describe scoped reservation intent and expected owner revision.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Unknown prior response blocks creating new intent for same order

# Integration

~~~text
Approved order line and capacity context
   ↓
Describe scoped reservation intent and expected owner revision
   ↓
Owner outcome lookup
~~~

# Scalability

Index scoped reservation request evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay reservation request without generating duplicate effects

# Resource safety

Validate current access before reading reservation request data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible reservation request proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact reservation request evidence status

# Testing

**Proposed; NotRun.** Two contender requests one qualifies; no duplicate write
