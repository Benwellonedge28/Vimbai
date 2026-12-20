<!-- Preserve deterministic offer lineage during conversion; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve deterministic offer lineage during conversion.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Unaccepted successor terms cannot qualify

# Integration

~~~text
Versioned offer accepted receipt
   ↓
Preserve deterministic offer lineage during conversion
   ↓
Order intake
~~~

# Scalability

Use a scoped from offer lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing from offer; identical replay preserves result

# Resource safety

Scope-check before loading from offer data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible from offer proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit from offer evidence status

# Testing

**Proposed; NotRun.** Original V1 at40 weak alternate V2 rejected
