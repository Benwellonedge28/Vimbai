<!-- Stage stock/capacity evidence query only; planned design only, no implementation claimed. -->

# Ownership

This file owns Stage stock/capacity evidence query only.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Request does not reserve or issue stock

# Integration

~~~text
Qualified item and location scope
   ↓
Stage stock/capacity evidence query only
   ↓
Order preflight
~~~

# Scalability

Index scoped availability request evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay availability request without generating duplicate effects

# Resource safety

Validate current access before reading availability request data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible availability request proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact availability request evidence status

# Testing

**Proposed; NotRun.** Two requests for last item require separate authoritative outcomes
