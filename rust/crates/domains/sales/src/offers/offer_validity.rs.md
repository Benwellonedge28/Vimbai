<!-- Evaluate exact offer validity at trusted as-of; planned design only, no implementation claimed. -->

# Ownership

This file owns Evaluate exact offer validity at trusted as-of.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Unknown cut or wrong Book offers can't qualify

# Integration

~~~text
Issue dates and Book context
   ↓
Evaluate exact offer validity at trusted as-of
   ↓
Acceptance preflight
~~~

# Scalability

Use a scoped offer validity lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing offer validity; identical replay preserves result

# Resource safety

Scope-check before loading offer validity data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible offer validity proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit offer validity evidence status

# Testing

**Proposed; NotRun.** Valid V1 can qualify after V2 created
