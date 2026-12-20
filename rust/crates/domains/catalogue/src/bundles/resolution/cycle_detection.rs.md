<!-- Reject self-reference or cyclic component use; planned design only, no implementation claimed. -->

# Ownership

This file owns Reject self-reference or cyclic component use.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

No partial qualified output from cycle

# Integration

~~~text
Qualified bundle graph
   ↓
Reject self-reference or cyclic component use
   ↓
Catalogue activation guard
~~~

# Scalability

Use a scoped cycle detection lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing cycle detection; identical replay preserves result

# Resource safety

Scope-check before loading cycle detection data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible cycle detection proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit cycle detection evidence status

# Testing

**Proposed; NotRun.** A-B-A fails before activation
