<!-- Assign scoped order display identifiers separate from opaque identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Assign scoped order display identifiers separate from opaque identity.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

A profile change does not renumber historical order

# Integration

~~~text
Authorized order create outcome and namespace
   ↓
Assign scoped order display identifiers separate from opaque identity
   ↓
Order list
~~~

# Scalability

Use a scoped numbering lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing numbering; identical replay preserves result

# Resource safety

Scope-check before loading numbering data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible numbering proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit numbering evidence status

# Testing

**Proposed; NotRun.** Same visible number in two Books doesn't merge orders
