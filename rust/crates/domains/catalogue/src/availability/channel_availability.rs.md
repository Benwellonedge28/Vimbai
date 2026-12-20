<!-- Represent evidence scope for named sales channel; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent evidence scope for named sales channel.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Online channel count can't replace unverified retail view

# Integration

~~~text
Channel binding and time-qualified Inventory evidence
   ↓
Represent evidence scope for named sales channel
   ↓
Retail display
~~~

# Scalability

Use a scoped channel availability lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing channel availability; identical replay preserves result

# Resource safety

Scope-check before loading channel availability data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible channel availability proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit channel availability evidence status

# Testing

**Proposed; NotRun.** Cached value for another channel doesn't qualify
