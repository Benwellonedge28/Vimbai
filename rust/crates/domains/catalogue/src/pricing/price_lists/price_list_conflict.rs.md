<!-- Report unresolved equal-rank list conflict; planned design only, no implementation claimed. -->

# Ownership

This file owns Report unresolved equal-rank list conflict.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Do not pick arbitrary price when ambiguity remains

# Integration

~~~text
Eligible list entries and qualified precedence
   ↓
Report unresolved equal-rank list conflict
   ↓
Price governance
~~~

# Scalability

Use a scoped price list conflict lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing price list conflict; identical replay preserves result

# Resource safety

Scope-check before loading price list conflict data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible price list conflict proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit price list conflict evidence status

# Testing

**Proposed; NotRun.** Conflicting R2 entries leave approved R1 stable
