<!-- Store named buyer decision for versioned offer; planned design only, no implementation claimed. -->

# Ownership

This file owns Store named buyer decision for versioned offer.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Acceptance can be applied once to exact identity

# Integration

~~~text
Buyer proof and versioned valid offer
   ↓
Store named buyer decision for versioned offer
   ↓
Offer conversion
~~~

# Scalability

Use a scoped offer acceptance lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing offer acceptance; identical replay preserves result

# Resource safety

Scope-check before loading offer acceptance data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible offer acceptance proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit offer acceptance evidence status

# Testing

**Proposed; NotRun.** Replay accepted V1 returns original record only
