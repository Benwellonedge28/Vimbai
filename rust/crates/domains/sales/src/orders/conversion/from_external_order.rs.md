<!-- Import externally sourced order provenance without duplicate; planned design only, no implementation claimed. -->

# Ownership

This file owns Import externally sourced order provenance without duplicate.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Same external ID with changed digest conflicts

# Integration

~~~text
External owner message proof and scoped operation
   ↓
Import externally sourced order provenance without duplicate
   ↓
Order intake
~~~

# Scalability

Use a scoped from external order lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing from external order; identical replay preserves result

# Resource safety

Scope-check before loading from external order data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible from external order proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit from external order evidence status

# Testing

**Proposed; NotRun.** Duplicate across POS/channel results once only
