<!-- Retain original source owner and identity alongside imported edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain original source owner and identity alongside imported edition.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Counts do not certify swapped vendors

# Integration

~~~text
Original import refs and verified issuer
   ↓
Retain original source owner and identity alongside imported edition
   ↓
Migration review
~~~

# Scalability

Index scoped provenance evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay provenance without generating duplicate effects

# Resource safety

Validate current access before reading provenance data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible provenance proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact provenance evidence status

# Testing

**Proposed; NotRun.** Equal counts with swapped vendor links blocks
