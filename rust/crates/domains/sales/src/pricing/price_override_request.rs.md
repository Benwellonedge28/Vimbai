<!-- Preserve explicit proposed override independent of authorization; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve explicit proposed override independent of authorization.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

An override request is not approval to change accepted amounts

# Integration

~~~text
Scoped actor intent and exact earlier price ref
   ↓
Preserve explicit proposed override independent of authorization
   ↓
Approval review
~~~

# Scalability

Index scoped price override request evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay price override request without generating duplicate effects

# Resource safety

Validate current access before reading price override request data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible price override request proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact price override request evidence status

# Testing

**Proposed; NotRun.** Draft override cannot touch 0.01 and 0.02 amounts
