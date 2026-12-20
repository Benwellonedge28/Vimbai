<!-- Bind scoped branch attribution; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind scoped branch attribution.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Distinct branch labels cannot authorize another seller's allocation

# Integration

~~~text
Branch identity owner
   ↓
Bind scoped branch attribution
   ↓
Split order read model
~~~

# Scalability

Index or page the scoped branch_context evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing branch_context

# Resource safety

Enforce permission before reading and limit branch_context data to configured bounds; no unsafe Rust

# Errors

Missing or revoked branch_context evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for branch_context

# Testing

**Proposed; NotRun.** Branch alias overlap keeps seller A and B separate
