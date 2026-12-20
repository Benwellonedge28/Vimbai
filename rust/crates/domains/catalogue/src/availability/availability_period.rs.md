<!-- Qualify exact availability proof intervals; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualify exact availability proof intervals.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Outside freshness interval not currently qualified

# Integration

~~~text
Effective availability metadata and trusted cut
   ↓
Qualify exact availability proof intervals
   ↓
Listing projection
~~~

# Scalability

Use a scoped availability period lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing availability period; identical replay preserves result

# Resource safety

Scope-check before loading availability period data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible availability period proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit availability period evidence status

# Testing

**Proposed; NotRun.** Cache old10 shown stale
