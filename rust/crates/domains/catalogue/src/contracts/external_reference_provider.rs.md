<!-- Represent qualified external vendor/source lookups; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent qualified external vendor/source lookups.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Equal vendor count does not validate swapped source IDs

# Integration

~~~text
Scoped external references and qualified owners
   ↓
Represent qualified external vendor/source lookups
   ↓
Catalogue import lookup
~~~

# Scalability

Index scoped external reference provider evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay external reference provider without generating duplicate effects

# Resource safety

Validate current access before reading external reference provider data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible external reference provider proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact external reference provider evidence status

# Testing

**Proposed; NotRun.** Import with swapped vendor refs blocked even matching count
