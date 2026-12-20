<!-- Retain accepted offer-to-order lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain accepted offer-to-order lineage.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Conversion creates at most one scoped proposal

# Integration

~~~text
Qualified offer acceptance and owner order proof
   ↓
Retain accepted offer-to-order lineage
   ↓
Sales status
~~~

# Scalability

Use a scoped conversion lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing conversion; identical replay preserves result

# Resource safety

Scope-check before loading conversion data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible conversion proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit conversion evidence status

# Testing

**Proposed; NotRun.** V1 accepted twice produces only original conversion outcome
