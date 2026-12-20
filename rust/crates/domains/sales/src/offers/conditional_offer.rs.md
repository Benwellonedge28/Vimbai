<!-- Maintain conditional offer evidence state; planned design only, no implementation claimed. -->

# Ownership

This file owns Maintain conditional offer evidence state.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Offer can be accepted only at named valid version with qualifying conditions

# Integration

~~~text
Issued offer and condition proof
   ↓
Maintain conditional offer evidence state
   ↓
Offer intake
~~~

# Scalability

Use a scoped conditional offer lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing conditional offer; identical replay preserves result

# Resource safety

Scope-check before loading conditional offer data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible conditional offer proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit conditional offer evidence status

# Testing

**Proposed; NotRun.** R1 expired rejects even when R2 active
