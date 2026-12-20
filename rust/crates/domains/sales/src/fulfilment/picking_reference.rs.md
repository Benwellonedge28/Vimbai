<!-- Link independent picking evidence without stock mutation; planned design only, no implementation claimed. -->

# Ownership

This file owns Link independent picking evidence without stock mutation.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Picking does not prove dispatch or acceptance

# Integration

~~~text
Warehouse source reference
   ↓
Link independent picking evidence without stock mutation
   ↓
Fulfilment dashboard
~~~

# Scalability

Use a scoped picking reference lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing picking reference; identical replay preserves result

# Resource safety

Scope-check before loading picking reference data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible picking reference proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit picking reference evidence status

# Testing

**Proposed; NotRun.** Qualified pick8, buyer accepted6 independent
