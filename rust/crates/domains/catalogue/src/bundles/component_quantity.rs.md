<!-- Keep exact component units and amounts by definition; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep exact component units and amounts by definition.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Quantity and unit basis cannot be silently changed

# Integration

~~~text
Bundle edition and Common quantity
   ↓
Keep exact component units and amounts by definition
   ↓
Composition resolution
~~~

# Scalability

Use a scoped component quantity lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing component quantity; identical replay preserves result

# Resource safety

Scope-check before loading component quantity data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible component quantity proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit component quantity evidence status

# Testing

**Proposed; NotRun.** Two pieces do not equate to incompatible unit
