<!-- Keep approved discount allocation evidence link; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep approved discount allocation evidence link.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Draft overrides don't change issued line price

# Integration

~~~text
Qualified discount ref and exact quote
   ↓
Keep approved discount allocation evidence link
   ↓
Price review
~~~

# Scalability

Use a scoped discount reference lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing discount reference; identical replay preserves result

# Resource safety

Scope-check before loading discount reference data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible discount reference proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit discount reference evidence status

# Testing

**Proposed; NotRun.** Unapproved override leaves0.01/0.02 allocation unchanged
