<!-- Maintain seller-scoped order line terms; planned design only, no implementation claimed. -->

# Ownership

This file owns Maintain seller-scoped order line terms.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

A seller's accepted quantities and customer scope aren't shared across sellers

# Integration

~~~text
Seller memberships and scoped order lines
   ↓
Maintain seller-scoped order line terms
   ↓
Split fulfilment
~~~

# Scalability

Use a scoped order line lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing order line; identical replay preserves result

# Resource safety

Scope-check before loading order line data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible order line proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit order line evidence status

# Testing

**Proposed; NotRun.** A six B four with 5 and 2 accepted leaves3 open
