<!-- Preserve explicit alternatives as separate terms; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve explicit alternatives as separate terms.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

One accepted offer cannot auto-select later alternative

# Integration

~~~text
Alternate issue versions and customer proof
   ↓
Preserve explicit alternatives as separate terms
   ↓
Sales conversion
~~~

# Scalability

Use a scoped alternative offer lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing alternative offer; identical replay preserves result

# Resource safety

Scope-check before loading alternative offer data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible alternative offer proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit alternative offer evidence status

# Testing

**Proposed; NotRun.** Select valid older alternative once without repricing
