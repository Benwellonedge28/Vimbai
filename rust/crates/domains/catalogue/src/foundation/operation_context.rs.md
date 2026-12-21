<!-- Bind original operation and source edition to scoped grant; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind original operation and source edition to scoped grant.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Cached authority cannot qualify replay after revocation

# Integration

~~~text
Current grants and staged publication context
   ↓
Bind original operation and source edition to scoped grant
   ↓
Catalogue mutation/replay
~~~

# Scalability

Index scoped operation context evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay operation context without generating duplicate effects

# Resource safety

Validate current access before reading operation context data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible operation context proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact operation context evidence status

# Testing

**Proposed; NotRun.** Duplicate publication with former access does not disclose
