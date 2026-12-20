<!-- Store seasonal schedule and unknown current quantity separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Store seasonal schedule and unknown current quantity separately.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Seasonal season active never proves sellable stock

# Integration

~~~text
Qualified calendar and stock facts
   ↓
Store seasonal schedule and unknown current quantity separately
   ↓
Catalogue listing
~~~

# Scalability

Use a scoped seasonal availability lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing seasonal availability; identical replay preserves result

# Resource safety

Scope-check before loading seasonal availability data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible seasonal availability proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit seasonal availability evidence status

# Testing

**Proposed; NotRun.** Current season and stale10 shows quantity unknown
