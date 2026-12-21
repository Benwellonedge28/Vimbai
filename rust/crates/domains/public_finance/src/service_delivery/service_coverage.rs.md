<!-- Public service coverage is not target achievement; planned design only, no implementation claimed. -->

# Ownership

This file owns exact observed coverage versus planned target and publication-safe aggregation.

# Does not own

This file does not own validating beneficiary identity externally, changing grant eligibility or declaring benefit impact.

# Invariants

Keep the planned target, eligible population, confirmed deliveries and coverage gaps separate. Deduplicate by scoped qualified delivery identity and exclude exposed beneficiary identities from ordinary aggregate release. A measured observation count may be valid even when survey coverage is incomplete; avoid implying unmet observations are zero.

# Integration

~~~text
Approved programme cut and qualified delivery receipts
   ↓
Public service coverage is not target achievement
   ↓
Public aggregate and oversight
~~~

# Scalability

Page expected/observed relations with fixed coverage denominator.

# Determinism

Freeze service period, exact delivery definitions and population vintage.

# Resource safety

Disclose only approved aggregated values and suppress low-granularity private links.

# Errors

IncompleteCoverage, PopulationMismatch, ReleaseDenied.

# Serialization

Programme edition, target and observed counts, coverage and sanitized output classification.

# Testing

**Proposed; NotRun.** 100 planned and 73 independently observed: report 73 observed, gap unresolved, no individual listings or claim of achieved target.
