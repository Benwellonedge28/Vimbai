<!-- Validate exact component basis and counts; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate exact component basis and counts.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Incompatible units not merged

# Integration

~~~text
Common unit and component refs
   ↓
Validate exact component basis and counts
   ↓
Bundle publication
~~~

# Scalability

Use a scoped quantity validation lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing quantity validation; identical replay preserves result

# Resource safety

Scope-check before loading quantity validation data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible quantity validation proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit quantity validation evidence status

# Testing

**Proposed; NotRun.** Two pieces and kilograms not directly matched
