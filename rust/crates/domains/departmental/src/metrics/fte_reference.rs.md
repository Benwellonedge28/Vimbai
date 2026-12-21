<!-- External FTE qualification reference; planned design only, no implementation claimed. -->

# Ownership

This file owns carry evidence-backed FTE into departmental reporting.

# Does not own

This file does not own deriving payroll or guessing hours.

# Invariants

18 approved hours over documented 36 schedule qualifies 0.5 only on matching basis.

# Integration

~~~text
HR hours receipt and official denominator
   ↓
External FTE qualification reference
   ↓
Departmental metrics
~~~

# Scalability

Page by worker and scoped period.

# Determinism

Pin schedule edition and exact representation.

# Resource safety

Missing schedule prevents default one.

# Errors

FTEEvidenceMissing.

# Serialization

Serialize exact ratio and denominator refs.

# Testing

**Proposed; NotRun.** Remove schedule and verify unavailable not 1.
