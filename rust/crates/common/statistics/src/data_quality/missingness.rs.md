<!-- Scoped missingness counts; planned design only, no implementation claimed. -->

# Ownership

This file owns counting eligible and absent observations.

# Does not own

This file does not own imputation or downstream decisions.

# Invariants

Missing is never zero; incompatible units cannot inflate the eligible denominator

# Integration

~~~text
Typed sample
   ↓
Scoped missingness counts
   ↓
Statistics and quality readers
~~~

# Scalability

Stream categorized counts

# Determinism

Freeze eligibility policy and sample edition

# Resource safety

Avoid disclosing underlying restricted values

# Errors

IncompatibleUnit, ExcludedScope and Absent remain distinct

# Serialization

Eligible and missing counts, sample edition and unit

# Testing

**Proposed; NotRun.** For [1, Missing, 3, 5] with explicit exclusion, report 3 eligible and 1 missing.
