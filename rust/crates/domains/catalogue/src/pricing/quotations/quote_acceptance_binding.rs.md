<!-- Bind exact accepted term revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact accepted term revision.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Acceptance on previous quote cannot change new edition

# Integration

~~~text
Qualified acceptance record and quote id
   ↓
Bind exact accepted term revision
   ↓
Sales quote projection
~~~

# Scalability

Use a scoped quote acceptance binding lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing quote acceptance binding; identical replay preserves result

# Resource safety

Scope-check before loading quote acceptance binding data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible quote acceptance binding proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit quote acceptance binding evidence status

# Testing

**Proposed; NotRun.** R1 accepted10 remains unchanged after12 published
