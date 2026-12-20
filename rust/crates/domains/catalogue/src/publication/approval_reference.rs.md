<!-- Link qualified exact edition approval evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Link qualified exact edition approval evidence.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Earlier approval cannot qualify changed publication proof

# Integration

~~~text
Versioned Workflow/approval decision
   ↓
Link qualified exact edition approval evidence
   ↓
Publication intake
~~~

# Scalability

Use a scoped approval reference lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing approval reference; identical replay preserves result

# Resource safety

Scope-check before loading approval reference data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible approval reference proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit approval reference evidence status

# Testing

**Proposed; NotRun.** Changed edition and same operation ID conflict
