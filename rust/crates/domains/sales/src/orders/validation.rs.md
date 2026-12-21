<!-- Validate frozen revision and exact quantities; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate frozen revision and exact quantities.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Version-mismatched approval denied before change

# Integration

~~~text
Order proposal and exact Workflow proof
   ↓
Validate frozen revision and exact quantities
   ↓
Order preflight
~~~

# Scalability

Use a scoped validation lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing validation; identical replay preserves result

# Resource safety

Scope-check before loading validation data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible validation proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit validation evidence status

# Testing

**Proposed; NotRun.** Changed quantity four to five invalidates old approval
