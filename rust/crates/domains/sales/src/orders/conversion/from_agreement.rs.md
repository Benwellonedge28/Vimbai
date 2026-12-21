<!-- Link agreed exact version with guarded order proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns Link agreed exact version with guarded order proposal.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Agreement departure cannot reuse old order approval

# Integration

~~~text
Scoped agreement edition and approved order evidence
   ↓
Link agreed exact version with guarded order proposal
   ↓
Order conversion
~~~

# Scalability

Use a scoped from agreement lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing from agreement; identical replay preserves result

# Resource safety

Scope-check before loading from agreement data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible from agreement proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit from agreement evidence status

# Testing

**Proposed; NotRun.** Change quantity on proposal and stale proof denies
