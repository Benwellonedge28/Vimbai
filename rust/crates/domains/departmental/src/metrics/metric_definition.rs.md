<!-- Explicit denominator behavior; planned design only, no implementation claimed. -->

# Ownership

This file owns define zero/missing outcomes for scoped service measures.

# Does not own

This file does not own changing scorecard action or thresholds automatically.

# Invariants

Claim 9/10 without accepted coverage cannot qualify achieved performance; zero denominator differs from missing evidence.

# Integration

~~~text
Approved metric definition and coverage
   ↓
Explicit denominator behavior
   ↓
Scorecard verifier
~~~

# Scalability

Aggregate qualified counts only under exact basis.

# Determinism

Pin method/period and typed denominator rule.

# Resource safety

Unknown not a default failure or zero.

# Errors

UndefinedDenominator, EvidenceMissing.

# Serialization

Store exact comparator fields and denominator quality.

# Testing

**Proposed; NotRun.** No coverage produces unknown, certified zero yields undefined ratio.
