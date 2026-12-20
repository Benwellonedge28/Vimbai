<!-- Check exact currency, scope and approved price revisions; planned design only, no implementation claimed. -->

# Ownership

This file owns Check exact currency, scope and approved price revisions.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Invalid successor list cannot overwrite active original

# Integration

~~~text
Qualified price-list snapshot and publication outcome
   ↓
Check exact currency, scope and approved price revisions
   ↓
Edition review
~~~

# Scalability

Use a scoped price list validation lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing price list validation; identical replay preserves result

# Resource safety

Scope-check before loading price list validation data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible price list validation proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit price list validation evidence status

# Testing

**Proposed; NotRun.** Reject unqualified R2 without changing R1 price
