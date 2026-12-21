<!-- Classify availability evidence at current trusted cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Classify availability evidence at current trusted cut.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Unsupported timestamps don't default to fresh

# Integration

~~~text
Document source time and qualified policy
   ↓
Classify availability evidence at current trusted cut
   ↓
Availability reader
~~~

# Scalability

Use a scoped freshness lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing freshness; identical replay preserves result

# Resource safety

Scope-check before loading freshness data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible freshness proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit freshness evidence status

# Testing

**Proposed; NotRun.** Missing current cutoff marks not qualified
