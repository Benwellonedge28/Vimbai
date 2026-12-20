<!-- Relate price scope and sales channel exactly; planned design only, no implementation claimed. -->

# Ownership

This file owns Relate price scope and sales channel exactly.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Wrong channel pricing cannot be used with hidden fallback

# Integration

~~~text
Channel and pricing evidence refs
   ↓
Relate price scope and sales channel exactly
   ↓
Quote verifier
~~~

# Scalability

Index scoped channel price reference evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay channel price reference without generating duplicate effects

# Resource safety

Validate current access before reading channel price reference data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible channel price reference proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact channel price reference evidence status

# Testing

**Proposed; NotRun.** Channel change needs separately allowed price basis
