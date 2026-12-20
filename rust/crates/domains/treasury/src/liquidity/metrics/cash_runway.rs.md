<!-- Compute only from covered comparable evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Advisory estimated time to depletion.

# Does not own

This file does not own Funding approval.

# Invariants

Missing burn or unverified cash leaves runway unqualified; no deterministic promise.

# Integration

~~~text
Covered cash plus documented burn
   ↓
Compute only from covered comparable evidence
   ↓
Decision report
~~~

# Scalability

Window bounded by policy.

# Determinism

Pin burn window.

# Resource safety

No divide by unknown.

# Errors

RunwayUnavailable.

# Serialization

Coverage and denominator refs.

# Testing

**Proposed; NotRun.** One unverified bank balance => partial estimate.
