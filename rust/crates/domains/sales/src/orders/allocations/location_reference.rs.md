<!-- Bind explicit order portion to authorized location; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind explicit order portion to authorized location.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Equal location names don't merge sellers or disclose cross-seller metadata

# Integration

~~~text
Qualified location evidence and seller scope
   ↓
Bind explicit order portion to authorized location
   ↓
Split order views
~~~

# Scalability

Use a scoped location reference lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing location reference; identical replay preserves result

# Resource safety

Scope-check before loading location reference data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible location reference proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit location reference evidence status

# Testing

**Proposed; NotRun.** A and B location names same but quantities stay scoped
