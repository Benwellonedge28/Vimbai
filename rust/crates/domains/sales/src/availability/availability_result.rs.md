<!-- Expose qualified evidence separate from committed reservation; planned design only, no implementation claimed. -->

# Ownership

This file owns Expose qualified evidence separate from committed reservation.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Unknown reply is not free or zero stock

# Integration

~~~text
Inventory availability and separate reservation proof
   ↓
Expose qualified evidence separate from committed reservation
   ↓
Sale proposal status
~~~

# Scalability

Index scoped availability result evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay availability result without generating duplicate effects

# Resource safety

Validate current access before reading availability result data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible availability result proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact availability result evidence status

# Testing

**Proposed; NotRun.** Winning last-unit query receipt doesn't reserve without owner result
