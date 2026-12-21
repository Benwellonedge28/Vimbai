<!-- Bind line count and fulfilment state to exact source proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind line count and fulfilment state to exact source proof.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Matching count alone can't identify same line

# Integration

~~~text
Scoped order and receipt line IDs
   ↓
Bind line count and fulfilment state to exact source proof
   ↓
Fulfilment reconciliation
~~~

# Scalability

Use a scoped fulfilment line lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing fulfilment line; identical replay preserves result

# Resource safety

Scope-check before loading fulfilment line data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible fulfilment line proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit fulfilment line evidence status

# Testing

**Proposed; NotRun.** Replay duplicated receipt preserves total
