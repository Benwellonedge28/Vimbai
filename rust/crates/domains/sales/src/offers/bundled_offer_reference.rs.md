<!-- Relate immutable bundle pricing and constituent refs; planned design only, no implementation claimed. -->

# Ownership

This file owns Relate immutable bundle pricing and constituent refs.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Allocated cents must exactly reconcile and not imply posting

# Integration

~~~text
Catalogue offer evidence and approved allocation
   ↓
Relate immutable bundle pricing and constituent refs
   ↓
Offer view
~~~

# Scalability

Use a scoped bundled offer reference lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing bundled offer reference; identical replay preserves result

# Resource safety

Scope-check before loading bundled offer reference data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible bundled offer reference proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit bundled offer reference evidence status

# Testing

**Proposed; NotRun.** 0.01 and 0.02 reconcile to 0.03 once
