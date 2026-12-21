<!-- Reference approved amount currency and any independent conversion; planned design only, no implementation claimed. -->

# Ownership

This file owns Reference approved amount currency and any independent conversion.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Mixed currency cannot silently default to base rate

# Integration

~~~text
Common currencies and qualified conversion proof
   ↓
Reference approved amount currency and any independent conversion
   ↓
Offer admission
~~~

# Scalability

Index scoped currency price reference evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay currency price reference without generating duplicate effects

# Resource safety

Validate current access before reading currency price reference data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible currency price reference proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact currency price reference evidence status

# Testing

**Proposed; NotRun.** Similar nominal totals without rate proof blocked
