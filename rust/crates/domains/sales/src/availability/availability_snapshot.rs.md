<!-- Pin advisory stock snapshot and scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Pin advisory stock snapshot and scope.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

A stale snapshot cannot authorize a last unit hold

# Integration

~~~text
Inventory owner cut
   ↓
Pin advisory stock snapshot and scope
   ↓
Sales context
~~~

# Scalability

Index scoped availability snapshot evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay availability snapshot without generating duplicate effects

# Resource safety

Validate current access before reading availability snapshot data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible availability snapshot proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact availability snapshot evidence status

# Testing

**Proposed; NotRun.** Both buyers see one at old cut but only qualified hold wins
