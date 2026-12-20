<!-- Link owner-reported production capacity evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Link owner-reported production capacity evidence.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Forecast quantity cannot substitute authoritative availability

# Integration

~~~text
Approved capacity provider and time cut
   ↓
Link owner-reported production capacity evidence
   ↓
Request review
~~~

# Scalability

Index scoped production capacity reference evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay production capacity reference without generating duplicate effects

# Resource safety

Validate current access before reading production capacity reference data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible production capacity reference proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact production capacity reference evidence status

# Testing

**Proposed; NotRun.** Unknown report remains unresolved instead of claiming last unit
