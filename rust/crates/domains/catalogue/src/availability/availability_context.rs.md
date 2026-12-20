<!-- Scope availability lookup dimensions and cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns Scope availability lookup dimensions and cutoff.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Signals from other scope cannot qualify same-count results

# Integration

~~~text
Book catalogue and location edges
   ↓
Scope availability lookup dimensions and cutoff
   ↓
Availability lookup
~~~

# Scalability

Use a scoped availability context lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing availability context; identical replay preserves result

# Resource safety

Scope-check before loading availability context data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible availability context proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit availability context evidence status

# Testing

**Proposed; NotRun.** Wrong location cached10 not valid proof
