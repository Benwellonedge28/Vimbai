<!-- Apply versioned precedence to eligible list candidates; planned design only, no implementation claimed. -->

# Ownership

This file owns Apply versioned precedence to eligible list candidates.

# Does not own

This file does not own External communications, movement of goods, custody, settlement or Ledger effects.

# Invariants

New priority not applied historically to accepted quote

# Integration

~~~text
Approved rules and pinned edition
   ↓
Apply versioned precedence to eligible list candidates
   ↓
Price selection review
~~~

# Scalability

Use a scoped price list priority lookup or fixed-cut pagination with configured resource limits

# Determinism

Pin exact owner IDs, edition and semantic digest before advancing price list priority; identical replay preserves result

# Resource safety

Scope-check before loading price list priority data, redact foreign metadata and avoid unsafe Rust

# Errors

Missing, stale or incompatible price list priority proof does not satisfy target qualification

# Serialization

Versioned exact values, scoped source identity and explicit price list priority evidence status

# Testing

**Proposed; NotRun.** Retain earlier list choice after higher priority R2
