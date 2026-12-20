<!-- Retain source-qualified stock reference without movement; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain source-qualified stock reference without movement.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

An old operational ref has no new freshness

# Integration

~~~text
Inventory durable proof
   ↓
Retain source-qualified stock reference without movement
   ↓
Offer read model
~~~

# Scalability

Use a scoped operational availability reference lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing operational availability reference; identical replay preserves result

# Resource safety

Scope-check before loading operational availability reference data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible operational availability reference proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit operational availability reference evidence status

# Testing

**Proposed; NotRun.** Active listing no fresh proof has status stale
