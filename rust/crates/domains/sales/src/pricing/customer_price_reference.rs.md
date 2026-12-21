<!-- Correlate scoped buyer price terms; planned design only, no implementation claimed. -->

# Ownership

This file owns Correlate scoped buyer price terms.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

A price for wrong buyer cannot qualify just from exact amount equality

# Integration

~~~text
Buyer-specific pricing record
   ↓
Correlate scoped buyer price terms
   ↓
Sale review
~~~

# Scalability

Index scoped customer price reference evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay customer price reference without generating duplicate effects

# Resource safety

Validate current access before reading customer price reference data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible customer price reference proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact customer price reference evidence status

# Testing

**Proposed; NotRun.** Buyer B proof not substituted for A
