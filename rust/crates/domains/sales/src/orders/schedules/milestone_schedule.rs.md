<!-- Scope recorded milestones to eligible accepted portions; planned design only, no implementation claimed. -->

# Ownership

This file owns Scope recorded milestones to eligible accepted portions.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

Billing basis limited to approved units only

# Integration

~~~text
Milestone terms and acceptance evidence
   ↓
Scope recorded milestones to eligible accepted portions
   ↓
Project Sales admin
~~~

# Scalability

Use a scoped milestone schedule lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing milestone schedule; identical replay preserves result

# Resource safety

Scope-check before loading milestone schedule data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible milestone schedule proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit milestone schedule evidence status

# Testing

**Proposed; NotRun.** Ten delivered and eight approved permits only eight billing input
