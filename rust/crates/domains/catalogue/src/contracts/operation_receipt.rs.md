<!-- Record durable import outcome identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Record durable import outcome identity.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Count match cannot prove same migration semantics

# Integration

~~~text
Original operation outcome and staged owner digest
   ↓
Record durable import outcome identity
   ↓
Importer reconciliation
~~~

# Scalability

Index scoped operation receipt evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay operation receipt without generating duplicate effects

# Resource safety

Validate current access before reading operation receipt data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible operation receipt proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact operation receipt evidence status

# Testing

**Proposed; NotRun.** Lost reply resolves same batch and rejects swapped vendor refs
