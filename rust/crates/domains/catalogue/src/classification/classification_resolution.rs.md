<!-- Resolve exact category ID in qualified scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve exact category ID in qualified scope.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Name-only fallback cannot bind the same label across catalogues

# Integration

~~~text
Catalogue scope evidence and taxonomy refs
   ↓
Resolve exact category ID in qualified scope
   ↓
Catalogue search
~~~

# Scalability

Index scoped classification resolution evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay classification resolution without generating duplicate effects

# Resource safety

Validate current access before reading classification resolution data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible classification resolution proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact classification resolution evidence status

# Testing

**Proposed; NotRun.** Same category label across catalogue scopes stays distinct
