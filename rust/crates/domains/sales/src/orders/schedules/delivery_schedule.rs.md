<!-- Retain expected delivery windows independently of observations; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain expected delivery windows independently of observations.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Scheduled milestone isn't observed receipt

# Integration

~~~text
Issued order schedule and exact line refs
   ↓
Retain expected delivery windows independently of observations
   ↓
Fulfilment view
~~~

# Scalability

Use a scoped delivery schedule lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing delivery schedule; identical replay preserves result

# Resource safety

Scope-check before loading delivery schedule data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible delivery schedule proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit delivery schedule evidence status

# Testing

**Proposed; NotRun.** Planned10 versus actual7 delivered retains separate figures
