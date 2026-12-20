<!-- Link qualified rejection to named quote rendition; planned design only, no implementation claimed. -->

# Ownership

This file owns Link qualified rejection to named quote rendition.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Rejecting new edition not rejection of unrelated prior acceptance

# Integration

~~~text
Buyer response proof
   ↓
Link qualified rejection to named quote rendition
   ↓
Offer history
~~~

# Scalability

Use a scoped rejection lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing rejection; identical replay preserves result

# Resource safety

Scope-check before loading rejection data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible rejection proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit rejection evidence status

# Testing

**Proposed; NotRun.** Reject V2 but retain accepted V1
