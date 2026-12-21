<!-- Relate authorized salesperson to scoped line allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns Relate authorized salesperson to scoped line allocation.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Report field does not widen access to other seller's data

# Integration

~~~text
Salesperson identity and access grant
   ↓
Relate authorized salesperson to scoped line allocation
   ↓
Detail view
~~~

# Scalability

Use a scoped salesperson reference lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing salesperson reference; identical replay preserves result

# Resource safety

Scope-check before loading salesperson reference data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible salesperson reference proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit salesperson reference evidence status

# Testing

**Proposed; NotRun.** A's salesperson not served B records
