<!-- Link scoped dispatch, receipt and acceptance staged facts; planned design only, no implementation claimed. -->

# Ownership

This file owns Link scoped dispatch, receipt and acceptance staged facts.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

One observed owner stage cannot prove the next

# Integration

~~~text
Warehouse and buyer owner evidence
   ↓
Link scoped dispatch, receipt and acceptance staged facts
   ↓
Order read model
~~~

# Scalability

Use a scoped fulfilment reference lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing fulfilment reference; identical replay preserves result

# Resource safety

Scope-check before loading fulfilment reference data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible fulfilment reference proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit fulfilment reference evidence status

# Testing

**Proposed; NotRun.** Eight dispatch seven received six accepted as distinct counts
