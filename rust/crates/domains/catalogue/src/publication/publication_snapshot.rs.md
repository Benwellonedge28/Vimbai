<!-- Preserve immutable candidate edition at read cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve immutable candidate edition at read cut.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Pinned snapshot doesn't perpetuate earlier grant

# Integration

~~~text
Catalogue edition metadata and live scope
   ↓
Preserve immutable candidate edition at read cut
   ↓
Authorized publication audit
~~~

# Scalability

Use a scoped publication snapshot lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing publication snapshot; identical replay preserves result

# Resource safety

Scope-check before loading publication snapshot data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible publication snapshot proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit publication snapshot evidence status

# Testing

**Proposed; NotRun.** Revoke after first page and second page contains no restricted fields
