<!-- Define quick ratio scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Versioned ratio and exclusion map.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

Exclude unsupported/held assets according to qualified policy; no defaults.

# Integration

~~~text
Eligible liquid assets and current liability evidence
   ↓
Define quick ratio scope
   ↓
Authorized scoped review projection
~~~

# Scalability

Page only the covered source population.

# Determinism

Pin original source revisions, effective cut and native units.

# Resource safety

No mutation from an incomplete observation or advisory projection.

# Errors

ScopeMismatch, EvidenceIncomplete.

# Serialization

Carry stable underlying references, effective cut and typed outcome.

# Testing

**Proposed; NotRun.** **NotRun.** A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity.
