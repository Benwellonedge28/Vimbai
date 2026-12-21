<!-- Record exact approved quantity axis and denomination; planned design only, no implementation claimed. -->

# Ownership

This file owns Record exact approved quantity axis and denomination.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Mixed units can't consume same price by nominal count

# Integration

~~~text
Qualified Catalogue basis and unit type
   ↓
Record exact approved quantity axis and denomination
   ↓
Offer preview
~~~

# Scalability

Index scoped quantity price reference evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay quantity price reference without generating duplicate effects

# Resource safety

Validate current access before reading quantity price reference data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible quantity price reference proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact quantity price reference evidence status

# Testing

**Proposed; NotRun.** Exact0.03 for named basis only
