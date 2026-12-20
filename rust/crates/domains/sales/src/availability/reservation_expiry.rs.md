<!-- Project owner-qualified release/expiry facts; planned design only, no implementation claimed. -->

# Ownership

This file owns Project owner-qualified release/expiry facts.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Client deadline alone doesn't entitle winning slot to be reused

# Integration

~~~text
Independent cutoff or expiry receipt
   ↓
Project owner-qualified release/expiry facts
   ↓
Sale availability reader
~~~

# Scalability

Index scoped reservation expiry evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay reservation expiry without generating duplicate effects

# Resource safety

Validate current access before reading reservation expiry data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible reservation expiry proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact reservation expiry evidence status

# Testing

**Proposed; NotRun.** Unknown winning result not released by timeout
