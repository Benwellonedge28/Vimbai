<!-- Enforce exact scope cuts separately from current grants; planned design only, no implementation claimed. -->

# Ownership

This file owns Enforce exact scope cuts separately from current grants.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Cursor cannot survive effective revocation

# Integration

~~~text
Authorized Scope and frozen catalogue revision
   ↓
Enforce exact scope cuts separately from current grants
   ↓
Catalogue browse
~~~

# Scalability

Index scoped scope evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay scope without generating duplicate effects

# Resource safety

Validate current access before reading scope data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible scope proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact scope evidence status

# Testing

**Proposed; NotRun.** Revocation after first page prevents return of second page
