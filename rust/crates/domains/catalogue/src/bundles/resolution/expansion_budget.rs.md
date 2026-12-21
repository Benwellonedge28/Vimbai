<!-- Bound expansion work and preserve partial coverage claims; planned design only, no implementation claimed. -->

# Ownership

This file owns Bound expansion work and preserve partial coverage claims.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

A resource-limited expansion isn't a complete verified result

# Integration

~~~text
Configured limits and authorized scope
   ↓
Bound expansion work and preserve partial coverage claims
   ↓
Discovery reader
~~~

# Scalability

Use a scoped expansion budget lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing expansion budget; identical replay preserves result

# Resource safety

Scope-check before loading expansion budget data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible expansion budget proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit expansion budget evidence status

# Testing

**Proposed; NotRun.** 501 eligible entries and interrupted second page remains incomplete
