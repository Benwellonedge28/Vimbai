<!-- Record qualified offer withdrawal; planned design only, no implementation claimed. -->

# Ownership

This file owns Record qualified offer withdrawal.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Withdrawal of later edition does not alter earlier accepted order

# Integration

~~~text
Authorized withdrawal and exact offer identity
   ↓
Record qualified offer withdrawal
   ↓
Offer status
~~~

# Scalability

Use a scoped offer withdrawal lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing offer withdrawal; identical replay preserves result

# Resource safety

Scope-check before loading offer withdrawal data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible offer withdrawal proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit offer withdrawal evidence status

# Testing

**Proposed; NotRun.** Withdraw V2 after R1 acceptance with V1 preserved
