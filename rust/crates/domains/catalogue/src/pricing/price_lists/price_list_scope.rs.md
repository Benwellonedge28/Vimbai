<!-- Validate list eligibility by named Catalogue/Book scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate list eligibility by named Catalogue/Book scope.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

A cross-scope same-price entry can't qualify

# Integration

~~~text
Qualified price scope and selected offering
   ↓
Validate list eligibility by named Catalogue/Book scope
   ↓
Price selector
~~~

# Scalability

Use a scoped price list scope lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing price list scope; identical replay preserves result

# Resource safety

Scope-check before loading price list scope data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible price list scope proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit price list scope evidence status

# Testing

**Proposed; NotRun.** Foreign list USD10 can't substitute original
