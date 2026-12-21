<!-- Require scope, source ownership and current read grant; planned design only, no implementation claimed. -->

# Ownership

This file owns Require scope, source ownership and current read grant.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Cached grant cannot authorize output after revoke

# Integration

~~~text
Scope proof and qualified catalogue edition
   ↓
Require scope, source ownership and current read grant
   ↓
Publication guard
~~~

# Scalability

Use a scoped publication validation lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing publication validation; identical replay preserves result

# Resource safety

Scope-check before loading publication validation data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible publication validation proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit publication validation evidence status

# Testing

**Proposed; NotRun.** Revoke after staging; nothing private leaves
