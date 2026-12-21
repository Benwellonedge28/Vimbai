<!-- Resolve qualified parent price-list version lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve qualified parent price-list version lineage.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Inheritance cannot rewrite frozen quote or bypass scoped qualification

# Integration

~~~text
Published price-list graph and versioned cutoff
   ↓
Resolve qualified parent price-list version lineage
   ↓
Pricing resolution
~~~

# Scalability

Use a scoped price list inheritance lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing price list inheritance; identical replay preserves result

# Resource safety

Scope-check before loading price list inheritance data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible price list inheritance proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit price list inheritance evidence status

# Testing

**Proposed; NotRun.** Parent R2 price12 doesn't rewire accepted R1 quote10
