<!-- Resolve each stable component at named qualified snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve each stable component at named qualified snapshot.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Absent exact component does not fall back to alias

# Integration

~~~text
Catalogue refs and exact scoped variants
   ↓
Resolve each stable component at named qualified snapshot
   ↓
Composition planner
~~~

# Scalability

Use a scoped component resolution lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing component resolution; identical replay preserves result

# Resource safety

Scope-check before loading component resolution data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible component resolution proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit component resolution evidence status

# Testing

**Proposed; NotRun.** Two constituents resolve precise IDs
