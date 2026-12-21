<!-- Attach qualified project and milestone references; planned design only, no implementation claimed. -->

# Ownership

This file owns Attach qualified project and milestone references.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Project assignment does not independently authorize billing

# Integration

~~~text
Project scope and accepted milestone evidence
   ↓
Attach qualified project and milestone references
   ↓
Project order overview
~~~

# Scalability

Use a scoped project reference lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing project reference; identical replay preserves result

# Resource safety

Scope-check before loading project reference data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible project reference proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit project reference evidence status

# Testing

**Proposed; NotRun.** Ten delivered but eight approved leaves two out of billing input
