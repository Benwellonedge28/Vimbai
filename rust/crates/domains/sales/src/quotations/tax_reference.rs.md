<!-- Store source-qualified tax basis references without tax computation; planned design only, no implementation claimed. -->

# Ownership

This file owns Store source-qualified tax basis references without tax computation.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Missing basis cannot silently become zero

# Integration

~~~text
Qualified tax owner refs and quote line revision
   ↓
Store source-qualified tax basis references without tax computation
   ↓
Offer review
~~~

# Scalability

Use a scoped tax reference lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing tax reference; identical replay preserves result

# Resource safety

Scope-check before loading tax reference data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible tax reference proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit tax reference evidence status

# Testing

**Proposed; NotRun.** Missing tax evidence remains unresolved despite exact money
