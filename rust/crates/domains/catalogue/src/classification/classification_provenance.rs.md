<!-- Retain imported category issuer and version evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain imported category issuer and version evidence.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Provenance gaps cannot be masked by matching total count

# Integration

~~~text
Qualified issuer observation
   ↓
Retain imported category issuer and version evidence
   ↓
Import migration verification
~~~

# Scalability

Index scoped classification provenance evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay classification provenance without generating duplicate effects

# Resource safety

Validate current access before reading classification provenance data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible classification provenance proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact classification provenance evidence status

# Testing

**Proposed; NotRun.** Equal counts and wrong issuer blocked
