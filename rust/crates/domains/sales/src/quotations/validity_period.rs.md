<!-- Represent exact quote interval and cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent exact quote interval and cutoff.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Wrong Book or expired quote can't convert

# Integration

~~~text
Qualified issued version and time policy
   ↓
Represent exact quote interval and cutoff
   ↓
Quote acceptance
~~~

# Scalability

Use a scoped validity period lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing validity period; identical replay preserves result

# Resource safety

Scope-check before loading validity period data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible validity period proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit validity period evidence status

# Testing

**Proposed; NotRun.** Still-valid V1 after V2 differs from expired V1
