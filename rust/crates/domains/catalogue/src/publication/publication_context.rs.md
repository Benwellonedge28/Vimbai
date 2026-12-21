<!-- Capture independently verified context and edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Capture independently verified context and edition.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Same operation with changed semantic revision not replay

# Integration

~~~text
Authenticated scope and publication proof
   ↓
Capture independently verified context and edition
   ↓
Publishing review
~~~

# Scalability

Use a scoped publication context lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing publication context; identical replay preserves result

# Resource safety

Scope-check before loading publication context data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible publication context proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit publication context evidence status

# Testing

**Proposed; NotRun.** Duplicate original event recognized without second effect
