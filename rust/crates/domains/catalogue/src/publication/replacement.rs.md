<!-- Link successor publication while preserving historic refs; planned design only, no implementation claimed. -->

# Ownership

This file owns Link successor publication while preserving historic refs.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

New listing alias cannot rewrite accepted offer lineage

# Integration

~~~text
Qualified old and new publication IDs
   ↓
Link successor publication while preserving historic refs
   ↓
History readers
~~~

# Scalability

Use a scoped replacement lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing replacement; identical replay preserves result

# Resource safety

Scope-check before loading replacement data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible replacement proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit replacement evidence status

# Testing

**Proposed; NotRun.** Rename and change publication with earlier quote still original
