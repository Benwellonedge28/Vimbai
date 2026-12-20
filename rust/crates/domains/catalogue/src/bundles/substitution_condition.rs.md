<!-- Bind explicit qualified replacement criteria; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind explicit qualified replacement criteria.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Old substitute consent cannot apply to new identity or graph cycle

# Integration

~~~text
Owner substitution rule and exact variant IDs
   ↓
Bind explicit qualified replacement criteria
   ↓
Bundle qualification
~~~

# Scalability

Use a scoped substitution condition lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing substitution condition; identical replay preserves result

# Resource safety

Scope-check before loading substitution condition data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible substitution condition proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit substitution condition evidence status

# Testing

**Proposed; NotRun.** A-B-A fails even with same label
