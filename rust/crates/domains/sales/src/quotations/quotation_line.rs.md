<!-- Freeze exact scoped quoted-line amounts and basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Freeze exact scoped quoted-line amounts and basis.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Unit and decimal precision must survive conversion

# Integration

~~~text
Named catalogue line and exact Money
   ↓
Freeze exact scoped quoted-line amounts and basis
   ↓
Sale proposal
~~~

# Scalability

Use a scoped quotation line lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing quotation line; identical replay preserves result

# Resource safety

Scope-check before loading quotation line data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible quotation line proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit quotation line evidence status

# Testing

**Proposed; NotRun.** 0.01 and 0.02 retain separate line amounts
