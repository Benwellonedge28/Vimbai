<!-- Report withdrawal as append-only local edition status; planned design only, no implementation claimed. -->

# Ownership

This file owns Report withdrawal as append-only local edition status.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

No historical evidence erasure when removing listing

# Integration

~~~text
Approved withdrawal outcome at cut
   ↓
Report withdrawal as append-only local edition status
   ↓
Catalogue search and history
~~~

# Scalability

Use a scoped withdrawal lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing withdrawal; identical replay preserves result

# Resource safety

Scope-check before loading withdrawal data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible withdrawal proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit withdrawal evidence status

# Testing

**Proposed; NotRun.** Original accepted quote still resolves after withdrawal
