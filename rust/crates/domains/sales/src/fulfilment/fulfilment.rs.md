<!-- Keep independent fulfilment evidence state per line; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep independent fulfilment evidence state per line.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Order state cannot substitute warehouse or buyer observation

# Integration

~~~text
Qualified dispatch, receipt and acceptance facts
   ↓
Keep independent fulfilment evidence state per line
   ↓
Fulfilment view
~~~

# Scalability

Use a scoped fulfilment lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing fulfilment; identical replay preserves result

# Resource safety

Scope-check before loading fulfilment data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible fulfilment proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit fulfilment evidence status

# Testing

**Proposed; NotRun.** Eight dispatched seven delivered six accepted
