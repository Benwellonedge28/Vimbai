<!-- Expose exact allowed query scope and evidence cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns Expose exact allowed query scope and evidence cutoff.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Stale permission cannot authorize private paging

# Integration

~~~text
Current Access Control evidence
   ↓
Expose exact allowed query scope and evidence cutoff
   ↓
Query guards
~~~

# Scalability

Index scoped authority provider evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay authority provider without generating duplicate effects

# Resource safety

Validate current access before reading authority provider data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible authority provider proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact authority provider evidence status

# Testing

**Proposed; NotRun.** Revocation mid-query blocks next page
