<!-- Carry exact cost evidence separately from sales display price; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry exact cost evidence separately from sales display price.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Cost or margin is not payment or requested settlement

# Integration

~~~text
Costing owner qualified result
   ↓
Carry exact cost evidence separately from sales display price
   ↓
Commercial reports
~~~

# Scalability

Index scoped cost reference evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay cost reference without generating duplicate effects

# Resource safety

Validate current access before reading cost reference data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible cost reference proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact cost reference evidence status

# Testing

**Proposed; NotRun.** Missing cost proof remains unknown while exact sale prices retained
