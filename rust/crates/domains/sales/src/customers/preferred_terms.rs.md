<!-- Record nonbinding preferred purchase terms edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Record nonbinding preferred purchase terms edition.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

New preferences cannot replace accepted prior pricing

# Integration

~~~text
Buyer profile and scoped terms snapshot
   ↓
Record nonbinding preferred purchase terms edition
   ↓
Quote staging
~~~

# Scalability

Index or page the scoped preferred_terms evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing preferred_terms

# Resource safety

Enforce permission before reading and limit preferred_terms data to configured bounds; no unsafe Rust

# Errors

Missing or revoked preferred_terms evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for preferred_terms

# Testing

**Proposed; NotRun.** Resumed basket with new preferences asks explicit new acceptance
