<!-- Source qualified branch stewardship per allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns Source qualified branch stewardship per allocation.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Branch binding is not settlement evidence

# Integration

~~~text
Scoped branch record and seller allocation
   ↓
Source qualified branch stewardship per allocation
   ↓
Order read model
~~~

# Scalability

Use a scoped branch reference lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing branch reference; identical replay preserves result

# Resource safety

Scope-check before loading branch reference data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible branch reference proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit branch reference evidence status

# Testing

**Proposed; NotRun.** Branch X observed payment not automatically settlement for B
